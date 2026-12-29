//! Only compiled for Apple silicon. The CLI and desktop settings are one
//! operation. The normal first-use reset baseline remains independent of the
//! single-use undo receipt. Credentials never enter that receipt.
pub(crate) mod apps;
pub(crate) mod claude_app;
mod transaction;

use crate::{
    claude, codex, codex_login,
    error::AppError,
    reset::{self, compute_hash},
    safe_fs,
};
use apps::Instance;
use claude_app::Entry;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use transaction::Files;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Client {
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "chatgpt")]
    Codex,
}

impl Client {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
        }
    }
    fn baseline(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex / ChatGPT",
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct History {
    entry: Option<Entry>,
    changed_while_running: Option<Instance>,
    undo: Option<Undo>,
}

#[derive(Serialize, Deserialize)]
struct Undo {
    revision: String,
    account: i64,
    before_hash: Option<String>,
    after_hash: String,
    key_hash: String,
    previous_entry: Option<Entry>,
    previous_selection: String,
    had_onboarding_marker: bool,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub(crate) struct DesktopStatus {
    in_sync: bool,
    needs_restart: bool,
    undo_revision: Option<String>,
}

fn random_id() -> Result<String, AppError> {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).map_err(|_| AppError::Other("无法生成配置标识".into()))?;
    bytes[6] = bytes[6] & 15 | 64;
    bytes[8] = bytes[8] & 63 | 128;
    let s = hex::encode(bytes);
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &s[..8],
        &s[8..12],
        &s[12..16],
        &s[16..20],
        &s[20..]
    ))
}

fn conflict() -> AppError {
    AppError::Other("配置已被其他程序修改，请重新检测。为保护现有设置，已停止覆盖".into())
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, AppError> {
    safe_fs::read_optional_no_recovery_locked(path)
}

struct Context {
    client: Client,
    home: PathBuf,
    exe: PathBuf,
}

impl Context {
    fn local(client: Client) -> Result<Self, AppError> {
        let home = dirs::home_dir()
            .ok_or_else(|| AppError::ConfigNotFound("无法获取用户主目录".into()))?;
        Ok(Self {
            client,
            home,
            exe: std::env::current_exe()?,
        })
    }

    fn config(&self) -> PathBuf {
        self.home.join(match self.client {
            Client::Claude => ".claude/settings.json",
            Client::Codex => ".codex/config.toml",
        })
    }

    fn marker(&self) -> PathBuf {
        self.home.join(".ai-helper/claude_onboarding_skipped")
    }

    fn receipt(&self) -> PathBuf {
        self.home.join(match self.client {
            Client::Claude => ".ai-helper/claude-desktop.json",
            Client::Codex => ".ai-helper/codex-desktop.json",
        })
    }

    fn history(&self) -> Result<(Option<Vec<u8>>, History), AppError> {
        let raw = read(&self.receipt())?;
        let saved = match &raw {
            None => History::default(),
            Some(bytes) => serde_json::from_slice(bytes)
                .map_err(|_| AppError::Other("桌面端恢复基线损坏，已停止修改".into()))?,
        };
        Ok((raw, saved))
    }

    fn login_matches(&self, raw: &[u8], key: &str) -> bool {
        std::str::from_utf8(raw).ok().is_some_and(|text| {
            codex_login::read_for_config_at(text, &self.home, &self.exe)
                .is_ok_and(|(saved, repair)| !repair && !saved.is_empty() && saved == key)
        })
    }

    fn save(
        &self,
        account: i64,
        running: Option<Instance>,
        url: &str,
        key: &str,
        model: &str,
    ) -> Result<(), AppError> {
        let path = self.config();
        safe_fs::with_file_lock(&path, || {
            let original = read(&path)?;
            let backup = safe_fs::backup_path(&path);
            let old_backup = read(&backup)?;
            let (receipt, history) = self.history()?;
            let mut files = Files::default();
            let (expected, entry, selection) = match self.client {
                Client::Claude => {
                    let raw = original
                        .as_ref()
                        .or(old_backup.as_ref())
                        .map(Vec::as_slice)
                        .unwrap_or_default();
                    let before = if raw.iter().all(u8::is_ascii_whitespace) {
                        serde_json::json!({})
                    } else {
                        serde_json::from_slice(raw).map_err(|_| {
                            AppError::Other(
                                "现有 Claude 配置损坏，已停止写入以免丢失安全规则".into(),
                            )
                        })?
                    };
                    let after =
                        claude::merge_claude_settings(before.clone(), url, key, Some(model))?;
                    if original.is_some()
                        && before == after
                        && history
                            .entry
                            .as_ref()
                            .is_some_and(|e| e.matches(self, url, key, model))
                    {
                        return Ok(());
                    }
                    let (entry, selection) = claude_app::configure(
                        self,
                        &mut files,
                        history.entry.as_ref(),
                        url,
                        key,
                        model,
                    )?;
                    (serde_json::to_vec_pretty(&after)?, Some(entry), selection)
                }
                Client::Codex => {
                    let expected = codex::edited_codex_contents(
                        original.as_deref(),
                        url,
                        Some(model),
                        codex::KeyBinding::Environment,
                    )?;
                    if original.as_ref() == Some(&expected) && self.login_matches(&expected, key) {
                        return Ok(());
                    }
                    (expected, None, String::new())
                }
            };
            let undo = Undo {
                revision: random_id()?,
                account,
                before_hash: original.as_deref().map(compute_hash),
                after_hash: compute_hash(&expected),
                key_hash: compute_hash(key.as_bytes()),
                previous_entry: history
                    .entry
                    .filter(|prior| entry.as_ref().is_some_and(|e| e.same_profile(prior))),
                previous_selection: selection,
                had_onboarding_marker: self.client == Client::Claude
                    && self.marker().try_exists()?,
            };
            let state = History {
                entry,
                changed_while_running: running,
                undo: Some(undo),
            };
            if original.is_some() {
                files.stage(&backup, old_backup, original.clone())?;
            }
            files.stage(&path, original.clone(), Some(expected.clone()))?;
            files.stage(&self.receipt(), receipt, Some(serde_json::to_vec(&state)?))?;

            let mut capture = reset::CaptureReceipt::new(self.client.baseline());
            let mut change = None;
            let mut skipped = false;
            let result = (|| {
                reset::capture_file_locked(&mut capture, &path)?;
                if read(&path)? != original {
                    return Err(conflict());
                }
                files.commit()?;
                match self.client {
                    Client::Claude => {
                        let revision = &state.entry.as_ref().ok_or_else(conflict)?.revision;
                        if claude_app::credential(self, revision)? != key {
                            return Err(conflict());
                        }
                        skipped = claude::skip_onboarding_at(
                            &self.home.join(".claude.json"),
                            &self.marker(),
                        )?;
                    }
                    Client::Codex => {
                        change = Some(codex_login::Change::install_inner(
                            &self.home,
                            &self.exe,
                            url,
                            key,
                            original.as_deref(),
                        )?);
                        let session = codex_login::current()?;
                        if session != key || !self.login_matches(&expected, key) {
                            return Err(AppError::Other(
                                "Codex 登录凭据写后验证失败，请检查钥匙串和登录项权限".into(),
                            ));
                        }
                        codex::verify_saved_config(
                            &path,
                            &expected,
                            url,
                            Some(model),
                            key,
                            session,
                        )?;
                    }
                }
                files.verify()?;
                safe_fs::verify_written(&path, &expected)?;
                reset::record_file_write(self.client.baseline(), &path, &expected)
            })();

            if let Err(primary) = result {
                let extra = if skipped {
                    claude::restore_onboarding_at(&self.home.join(".claude.json"), &self.marker())
                        .map(|_| ())
                } else {
                    change.map_or(Ok(()), codex_login::Change::rollback)
                };
                // Files knows exactly which writes committed. CaptureReceipt
                // only owns the long-term baseline; don't roll a later edit back.
                let failure = files.rollback(primary, extra);
                return Err(reset::discard_capture_locked(capture, failure));
            }
            if let Some(change) = change {
                change.commit();
                #[cfg(not(test))]
                std::env::set_var(codex::LEGACY_ENV_KEY, key);
            }
            Ok(())
        })
    }

    fn undo(
        &self,
        account: i64,
        revision: &str,
        running: Option<Instance>,
    ) -> Result<(), AppError> {
        let path = self.config();
        safe_fs::with_file_lock(&path, || {
            let (raw, history) = self.history()?;
            let undo = history
                .undo
                .filter(|u| u.account == account && u.revision == revision)
                .ok_or_else(|| {
                    AppError::Other("没有可撤销的配置，或账号及配置已变化，请重新检测".into())
                })?;
            let current = read(&path)?.ok_or_else(conflict)?;
            if compute_hash(&current) != undo.after_hash {
                return Err(conflict());
            }
            let prior = if let Some(hash) = undo.before_hash {
                let bytes = read(&safe_fs::backup_path(&path))?.ok_or_else(conflict)?;
                if compute_hash(&bytes) != hash {
                    return Err(conflict());
                }
                Some(bytes)
            } else {
                None
            };
            let mut files = Files::default();
            match self.client {
                Client::Claude => {
                    claude_app::restore(
                        &self.home,
                        &mut files,
                        history.entry.as_ref().ok_or_else(conflict)?,
                        undo.previous_entry.as_ref(),
                        Some(&undo.previous_selection),
                    )?;
                }
                Client::Codex => {
                    let key = codex_login::current()?;
                    if compute_hash(key.as_bytes()) != undo.key_hash
                        || !self.login_matches(&current, &key)
                    {
                        return Err(conflict());
                    }
                }
            }
            let restored = History {
                entry: undo.previous_entry,
                changed_while_running: running,
                undo: None,
            };
            files.stage(&path, Some(current), prior.clone())?;
            files.stage(&self.receipt(), raw, Some(serde_json::to_vec(&restored)?))?;
            let mut change = None;
            let result = (|| {
                files.commit()?;
                if self.client == Client::Codex {
                    change = Some(codex_login::Change::undo(
                        &self.home,
                        &self.exe,
                        prior.as_deref(),
                    )?);
                } else if !undo.had_onboarding_marker {
                    claude::restore_onboarding_at(&self.home.join(".claude.json"), &self.marker())?;
                }
                files.verify()?;
                if let Some(bytes) = prior.as_deref() {
                    reset::record_file_write(self.client.baseline(), &path, bytes)?;
                }
                Ok(())
            })();
            if let Err(error) = result {
                return Err(
                    files.rollback(error, change.map_or(Ok(()), codex_login::Change::rollback))
                );
            }
            if let Some(change) = change {
                change.commit();
                #[cfg(not(test))]
                match codex_login::current() {
                    Ok(value) if !value.is_empty() => {
                        std::env::set_var(codex::LEGACY_ENV_KEY, value)
                    }
                    _ => std::env::remove_var(codex::LEGACY_ENV_KEY),
                }
            }
            Ok(())
        })
    }

    fn prepare_reset(&self) -> Result<Option<PreparedReset>, AppError> {
        let (raw, state) = self.history()?;
        if raw.is_none() {
            return Ok(None);
        }
        let mut files = Files::default();
        if self.client == Client::Claude {
            if let Some(entry) = state.entry {
                claude_app::restore(&self.home, &mut files, &entry, None, None)?;
            }
        }
        files.stage(&self.receipt(), raw, None)?;
        Ok(Some(PreparedReset {
            path: self.config(),
            files,
        }))
    }
}

/// Check the desktop files before the regular reset touches the CLI. Hold
/// only staged changes across the CLI reset, which takes its own file lock.
pub(crate) struct PreparedReset {
    path: PathBuf,
    files: Files,
}

impl PreparedReset {
    pub(crate) fn commit(mut self) -> Result<(), AppError> {
        safe_fs::with_file_lock(&self.path, || {
            self.files
                .commit()
                .map_err(|e| self.files.rollback(e, Ok(())))
        })
    }
}

#[cfg(not(test))]
pub(crate) fn save(client: Client, url: &str, key: &str, model: &str) -> Result<(), AppError> {
    let account = crate::auth::desktop_account()
        .ok_or_else(|| AppError::Other("请先登录 AI Helper".into()))?;
    Context::local(client)?.save(account, client.instance(), url, key, model)
}

pub(crate) fn undo(client: Client, revision: &str) -> Result<(), AppError> {
    let account = crate::auth::desktop_account()
        .ok_or_else(|| AppError::Other("请先登录 AI Helper".into()))?;
    Context::local(client)?.undo(account, revision, client.instance())
}

#[cfg(not(test))]
pub(crate) fn prepare_reset(name: &str) -> Result<Option<PreparedReset>, AppError> {
    if let Some(client) = [Client::Claude, Client::Codex]
        .into_iter()
        .find(|c| c.baseline() == name)
    {
        let cx = Context::local(client)?;
        if cx.receipt().try_exists()? {
            return safe_fs::with_file_lock(&cx.config(), || cx.prepare_reset());
        }
    }
    Ok(None)
}

fn pending_restart(client: Client, instance: Instance) -> bool {
    Context::local(client)
        .and_then(|cx| cx.history())
        .is_ok_and(|(_, h)| h.changed_while_running == Some(instance))
}

pub(crate) fn status(
    client: Client,
    url: &str,
    key: &str,
    model: &str,
    valid: bool,
) -> DesktopStatus {
    let Ok(cx) = Context::local(client) else {
        return DesktopStatus::default();
    };
    let Ok((_, history)) = cx.history() else {
        return DesktopStatus::default();
    };
    let in_sync = valid
        && !key.trim().is_empty()
        && !url.trim().is_empty()
        && !model.trim().is_empty()
        && match client {
            Client::Claude => history.entry.is_some_and(|e| {
                e.same_target(url, model)
                    && claude_app::checked_key(&cx, &e).is_ok_and(|saved| saved == key)
            }),
            Client::Codex => true,
        };
    let needs_restart = history
        .changed_while_running
        .is_some_and(|id| client.instance() == Some(id));
    DesktopStatus {
        in_sync,
        needs_restart,
        undo_revision: history
            .undo
            .filter(|u| Some(u.account) == crate::auth::desktop_account())
            .map(|u| u.revision),
    }
}

#[cfg(test)]
mod tests;

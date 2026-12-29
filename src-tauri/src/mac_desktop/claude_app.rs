//! Claude Desktop uses its own third-party inference library. Make a single
//! AI Helper entry; never read, copy or rewrite the user's other profiles.
//! https://claude.com/docs/third-party/claude-desktop/credential-helper
use super::{conflict, random_id, read, transaction::Files, Context};
use crate::{error::AppError, reset::compute_hash};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const HELPER: &str = "--claude-desktop-credential";
const LIBRARY: &str = "Library/Application Support/Claude-3p/configLibrary";
const META: &str = "_meta.json";

fn invalid() -> AppError {
    AppError::Other("Claude App 的配置库格式有误，已保留原设置".into())
}

fn managed() -> AppError {
    AppError::Other("Claude App 由组织管理，本地网关设置不会生效".into())
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => c.is_ascii_hexdigit() && !c.is_ascii_uppercase(),
        })
}

fn check_management(home: &Path) -> Result<(), AppError> {
    let root = Path::new("/Library/Managed Preferences");
    let plist = "com.anthropic.claudefordesktop.plist";
    let mut files = vec![
        root.join(plist),
        home.join("Library/Managed Preferences").join(plist),
    ];
    if let Some(name) = home.file_name() {
        files.push(root.join(name).join(plist));
    }
    for file in files {
        if file.try_exists()? {
            let settings = plist::Value::from_file(file).map_err(|_| managed())?;
            if settings.as_dictionary().is_none_or(|map| {
                map.keys().any(|key| {
                    key.starts_with("inference")
                        || key.starts_with("bootstrap")
                        || key == "deploymentMode"
                })
            }) {
                return Err(managed());
            }
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone)]
pub(super) struct Entry {
    id: String,
    return_to: String,
    created_index: bool,
    helper: PathBuf,
    pub(super) revision: String,
    url: String,
    model: String,
    key_hash: String,
}

impl Entry {
    fn profile(&self) -> Value {
        json!({
            "inferenceProvider": "gateway",
            "inferenceGatewayBaseUrl": self.url,
            "inferenceGatewayAuthScheme": "bearer",
            "inferenceCredentialKind": "helper-script",
            "inferenceCredentialHelper": self.helper,
            "inferenceCredentialHelperArgs": [HELPER, self.revision],
            "inferenceModels": [self.model],
            "deploymentMode": "3p",
        })
    }

    fn path(&self, dir: &Path) -> Result<PathBuf, AppError> {
        if !valid_id(&self.id)
            || !valid_id(&self.revision)
            || (!self.return_to.is_empty() && !valid_id(&self.return_to))
        {
            return Err(invalid());
        }
        Ok(dir.join(format!("{}.json", self.id)))
    }

    fn check_file(&self, dir: &Path) -> Result<Vec<u8>, AppError> {
        let bytes = read(&self.path(dir)?)?.ok_or_else(conflict)?;
        if serde_json::from_slice::<Value>(&bytes).ok().as_ref() != Some(&self.profile()) {
            return Err(conflict());
        }
        Ok(bytes)
    }

    pub(super) fn same_profile(&self, other: &Entry) -> bool {
        self.id == other.id
    }

    pub(super) fn same_target(&self, url: &str, model: &str) -> bool {
        self.url == root_url(url) && self.model == model
    }

    pub(super) fn matches(&self, cx: &Context, url: &str, key: &str, model: &str) -> bool {
        self.helper == cx.exe
            && self.same_target(url, model)
            && self.key_hash == compute_hash(key.as_bytes())
            && !key.is_empty()
            && Library::load(&cx.home).is_ok_and(|lib| {
                lib.active() == self.id
                    && lib.contains(&self.id)
                    && self.check_file(&lib.dir).is_ok()
            })
    }
}

pub(super) fn root_url(url: &str) -> &str {
    let base = url.trim().trim_end_matches('/');
    base.strip_suffix("/v1").unwrap_or(base)
}

struct Library {
    dir: PathBuf,
    raw: Option<Vec<u8>>,
    meta: Value,
}

impl Library {
    fn load(home: &Path) -> Result<Self, AppError> {
        check_management(home)?;
        let dir = home.join(LIBRARY);
        if dir.is_symlink() || dir.parent().is_some_and(Path::is_symlink) {
            return Err(invalid());
        }
        let raw = read(&dir.join(META))?;
        let meta = match raw.as_deref() {
            Some(bytes) => serde_json::from_slice(bytes).map_err(|_| invalid())?,
            None => json!({"appliedId": "", "entries": []}),
        };
        if meta.get("hybridPointer").is_some_and(|v| !v.is_null()) {
            return Err(managed());
        }
        let active = meta["appliedId"].as_str().ok_or_else(invalid)?;
        let entries = meta["entries"].as_array().ok_or_else(invalid)?;
        let mut ids = std::collections::HashSet::new();
        for entry in entries {
            let id = entry["id"]
                .as_str()
                .filter(|s| valid_id(s))
                .ok_or_else(invalid)?;
            if !ids.insert(id) || !entry["name"].is_string() {
                return Err(invalid());
            }
        }
        if !active.is_empty() && !ids.contains(active) {
            return Err(invalid());
        }
        Ok(Self { dir, raw, meta })
    }

    fn active(&self) -> &str {
        self.meta["appliedId"].as_str().unwrap_or("")
    }

    fn contains(&self, id: &str) -> bool {
        self.meta["entries"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| item["id"] == id))
    }

    fn stage(self, files: &mut Files, remove_empty: bool) -> Result<(), AppError> {
        let empty = remove_empty && self.meta == json!({"appliedId": "", "entries": []});
        let next = if empty {
            None
        } else if self
            .raw
            .as_deref()
            .and_then(|raw| serde_json::from_slice::<Value>(raw).ok())
            .as_ref()
            == Some(&self.meta)
        {
            return Ok(());
        } else {
            Some(serde_json::to_vec_pretty(&self.meta)?)
        };
        files.stage(&self.dir.join(META), self.raw, next)
    }
}

pub(super) fn configure(
    cx: &Context,
    files: &mut Files,
    current: Option<&Entry>,
    url: &str,
    key: &str,
    model: &str,
) -> Result<(Entry, String), AppError> {
    if cx.exe.starts_with("/Volumes") || cx.exe.to_string_lossy().contains("/AppTranslocation/") {
        return Err(AppError::Other(
            "请先将 AI Helper 拖入应用程序文件夹，再配置 Claude App".into(),
        ));
    }
    if key.is_empty()
        || !key.bytes().all(|v| v.is_ascii_graphic())
        || model.trim().is_empty()
        || url.contains(['?', '#'])
    {
        return Err(AppError::Other(
            "Claude App 的网关地址、密钥或模型无效".into(),
        ));
    }
    let mut lib = Library::load(&cx.home)?;
    let active = lib.active().to_owned();
    // A clean uninstall can remove both the profile and its index entry.
    // Only recreate it when neither remains. Never adopt a foreign entry.
    let current = match current {
        Some(item) if !lib.contains(&item.id) && !item.path(&lib.dir)?.try_exists()? => None,
        other => other,
    };
    let (id, return_to, created_index, old) = if let Some(item) = current {
        let prior = item.check_file(&lib.dir)?;
        if !lib.contains(&item.id) {
            return Err(conflict());
        }
        (
            item.id.clone(),
            item.return_to.clone(),
            item.created_index,
            Some(prior),
        )
    } else {
        let id = random_id()?;
        lib.meta["entries"]
            .as_array_mut()
            .ok_or_else(invalid)?
            .push(json!({"id": id, "name": "AI Helper"}));
        (id, active.clone(), lib.raw.is_none(), None)
    };
    let next = Entry {
        id,
        return_to,
        created_index,
        revision: random_id()?,
        helper: cx.exe.clone(),
        url: root_url(url).to_owned(),
        model: model.to_owned(),
        key_hash: compute_hash(key.as_bytes()),
    };
    files.stage(
        &next.path(&lib.dir)?,
        old,
        Some(serde_json::to_vec_pretty(&next.profile())?),
    )?;
    lib.meta["appliedId"] = json!(next.id);
    lib.stage(files, false)?;
    Ok((next, active))
}

/// With no explicit previous selection this is a full restore. Preserve a
/// user's later selection, and leave every entry we do not own in place.
pub(super) fn restore(
    home: &Path,
    files: &mut Files,
    current: &Entry,
    previous: Option<&Entry>,
    selection: Option<&str>,
) -> Result<(), AppError> {
    let mut lib = Library::load(home)?;
    if selection.is_some() && lib.active() != current.id {
        return Err(conflict());
    }
    let path = current.path(&lib.dir)?;
    let old = if selection.is_none() && !path.try_exists()? {
        // Claude may already have removed its local library on uninstall.
        // A full reset can clear an orphaned reference. Undo remains strict.
        None
    } else {
        Some(current.check_file(&lib.dir)?)
    };
    if lib.active() == current.id {
        let mut id = selection.unwrap_or(&current.return_to);
        if !id.is_empty()
            && (!valid_id(id) || !lib.contains(id) || !lib.dir.join(format!("{id}.json")).is_file())
        {
            if selection.is_some() {
                return Err(conflict());
            }
            id = "";
        }
        lib.meta["appliedId"] = json!(id);
    }
    if let Some(prior) = previous {
        if prior.id != current.id || !lib.contains(&prior.id) {
            return Err(conflict());
        }
        files.stage(
            &path,
            old,
            Some(serde_json::to_vec_pretty(&prior.profile())?),
        )?;
        lib.stage(files, false)
    } else {
        lib.meta["entries"]
            .as_array_mut()
            .ok_or_else(invalid)?
            .retain(|item| item["id"] != current.id);
        if lib.raw.is_some() {
            lib.stage(files, current.created_index)?;
        }
        files.stage(&path, old, None)
    }
}

pub(super) fn credential(cx: &Context, revision: &str) -> Result<String, AppError> {
    let state = cx.history()?.1;
    let entry = state.entry.ok_or_else(conflict)?;
    if revision != entry.revision {
        return Err(conflict());
    }
    checked_key(cx, &entry)
}

pub(super) fn checked_key(cx: &Context, entry: &Entry) -> Result<String, AppError> {
    let raw = read(&cx.config())?.ok_or_else(conflict)?;
    let cli: Value = serde_json::from_slice(&raw).map_err(|_| invalid())?;
    let env = &cli["env"];
    let key = env["ANTHROPIC_AUTH_TOKEN"].as_str().ok_or_else(conflict)?;
    let url = env["ANTHROPIC_BASE_URL"].as_str().ok_or_else(conflict)?;
    let model = cli["model"].as_str().ok_or_else(conflict)?;
    if !entry.matches(cx, url, key, model)
        || env["ANTHROPIC_MODEL"] != model
        || crate::claude::TIER_MODEL_ENV
            .iter()
            .any(|name| env[*name] != model)
    {
        return Err(conflict());
    }
    crate::credential_policy::validate_key_destination(
        key,
        url,
        &crate::credential_policy::default_managed_origins(),
        crate::credential_policy::loopback_http_allowed(),
    )
    .map_err(|_| conflict())?;
    Ok(key.into())
}

#[cfg(not(test))]
pub(crate) fn run_credential_helper_if_requested() {
    use std::io::{IsTerminal, Write};
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(HELPER)) {
        return;
    }
    // This mode is invoked directly by Claude. No GUI, terminal, shell,
    // telemetry, banners or credential in argv, stderr or the receipt.
    let mut supply = || -> Option<()> {
        let revision = args.next()?.into_string().ok()?;
        if !valid_id(&revision)
            || args.next().is_some()
            || std::io::stdout().is_terminal()
            || std::env::var_os("CLAUDE_HELPER_CONTEXT").is_none()
        {
            return None;
        }
        let cx = Context::local(super::Client::Claude).ok()?;
        let key =
            crate::safe_fs::with_read_only_file_lock(&cx.config(), || credential(&cx, &revision))
                .ok()?;
        writeln!(std::io::stdout().lock(), "{key}").ok()
    };
    std::process::exit(if supply().is_some() { 0 } else { 1 })
}

//! Apple silicon desktop clients. Never give LaunchServices a CLI, a bundle's
//! inner executable or an arbitrary path supplied by the webview.
use super::Client;
use crate::app_paths::DetectedPathInfo;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use sysinfo::System;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Instance {
    pid: u32,
    started: u64,
}

impl Client {
    fn bundle_id(self) -> &'static str {
        match self {
            Self::Claude => crate::app_paths::CLAUDE_DESKTOP_BUNDLE_ID,
            Self::Codex => "com.openai.codex",
        }
    }

    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["Claude.app"],
            // The current Codex desktop client ships as ChatGPT.app. The
            // unrelated older ChatGPT client has a different identifier.
            Self::Codex => &["Codex.app", "ChatGPT.app"],
        }
    }

    fn bundle(self, path: &Path) -> Option<PathBuf> {
        let app = if path.extension().is_some_and(|ext| ext == "app") {
            path
        } else {
            let macos = path.parent()?;
            if macos.file_name()? != "MacOS" || macos.parent()?.file_name()? != "Contents" {
                return None;
            }
            macos.parent()?.parent()?
        };
        if !app.is_absolute() || app.extension()? != "app" || !app.is_dir() {
            return None;
        }
        let info = plist::Value::from_file(app.join("Contents/Info.plist")).ok()?;
        let fields = info.as_dictionary()?;
        if fields.get("CFBundleIdentifier")?.as_string()? != self.bundle_id() {
            return None;
        }
        let name = fields.get("CFBundleExecutable")?.as_string()?;
        if name.is_empty() || name.contains('/') {
            return None;
        }
        let binary = app.join("Contents/MacOS").join(name);
        (binary.is_file() && (path == app || path == binary)).then(|| app.to_path_buf())
    }

    fn running(self, system: &System) -> Option<(PathBuf, Instance)> {
        system.processes().iter().find_map(|(pid, process)| {
            let exe = process.exe()?;
            // Avoid parsing plists for every GUI process on the machine.
            if !matches!(
                exe.file_name()?.to_str()?,
                "Claude" | "Codex" | "ChatGPT" | "Electron"
            ) {
                return None;
            }
            Some((
                self.bundle(exe)?,
                Instance {
                    pid: pid.as_u32(),
                    started: process.start_time(),
                },
            ))
        })
    }

    pub(super) fn instance(self) -> Option<Instance> {
        self.running(&system()).map(|(_, instance)| instance)
    }

    pub(crate) fn is_running(self) -> bool {
        self.instance().is_some()
    }

    fn installed(self, custom_path: Option<&str>) -> Option<PathBuf> {
        if let Some(bundle) = custom_path.and_then(|p| self.bundle(Path::new(p))) {
            return Some(bundle);
        }
        let roots = std::iter::once(PathBuf::from("/Applications"))
            .chain(dirs::home_dir().map(|p| p.join("Applications")));
        for root in roots {
            for name in self.names() {
                if let Some(app) = self.bundle(&root.join(name)) {
                    return Some(app);
                }
            }
        }
        crate::app_paths::find_app_via_mdfind(self.bundle_id()).and_then(|path| self.bundle(&path))
    }

    fn locate(self, system: &System) -> Option<(PathBuf, Option<Instance>)> {
        if let Some((path, instance)) = self.running(system) {
            return Some((path, Some(instance)));
        }
        let saved = match self {
            Self::Codex => crate::app_paths::load_app_paths().chatgpt_client_path,
            Self::Claude => None,
        };
        self.installed(saved.as_deref()).map(|path| (path, None))
    }

    pub(crate) fn detect(self, system: &System) -> DetectedPathInfo {
        let found = self.locate(system);
        let is_running = found.as_ref().is_some_and(|(_, run)| run.is_some());
        let exists = found.is_some();
        DetectedPathInfo {
            app_type: match self {
                Self::Claude => "claude_desktop",
                Self::Codex => "chatgpt",
            }
            .into(),
            path: found
                .map(|(path, _)| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            exists,
            is_running,
            source: if is_running {
                "running_process"
            } else if exists {
                "bundle_id"
            } else {
                "not_found"
            }
            .into(),
            extra_info: exists.then(|| format!("{} 桌面版", self.name())),
        }
    }
}

pub(crate) fn system() -> System {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        sysinfo::ProcessRefreshKind::new().with_exe(sysinfo::UpdateKind::Always),
    );
    sys
}

#[derive(Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub(crate) enum OpenResult {
    Opened,
    Activated,
    RestartNeeded,
    Missing,
}

// ChatGPT.app also has a regular chat surface. Request a Codex composer on
// cold start. Re-activating an existing window must keep its current thread.
fn launch_command(client: Client, bundle: &Path, running: bool) -> Command {
    let mut command = Command::new("/usr/bin/open");
    if client == Client::Codex && !running && bundle.file_name().is_some_and(|n| n == "ChatGPT.app")
    {
        command.arg("-a").arg(bundle).arg("codex://new?mode=codex");
    } else {
        command.arg(bundle);
    }
    command
}

pub(crate) fn open(client: Client) -> Result<OpenResult, String> {
    let Some((bundle, running)) = client.locate(&system()) else {
        return Ok(OpenResult::Missing);
    };
    let needs_restart = running.is_some_and(|active| super::pending_restart(client, active));
    let status = launch_command(client, &bundle, running.is_some())
        .status()
        .map_err(|_| format!("系统未能打开 {}", client.name()))?;
    if !status.success() {
        return Err(format!("请检查 {} 是否完整安装在应用程序中", client.name()));
    }
    Ok(if needs_restart {
        OpenResult::RestartNeeded
    } else if running.is_some() {
        OpenResult::Activated
    } else {
        OpenResult::Opened
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cold_start_of_the_combined_client_selects_a_new_codex_composer() {
        for (client, name, running, select_mode) in [
            (Client::Claude, "Claude", false, false),
            (Client::Claude, "Claude", true, false),
            (Client::Codex, "Codex", false, false),
            (Client::Codex, "ChatGPT", false, true),
            (Client::Codex, "ChatGPT", true, false),
        ] {
            let path = format!("/Applications/Private Apps/{name}.app");
            let command = launch_command(client, Path::new(&path), running);
            assert_eq!(command.get_program(), "/usr/bin/open");
            let args: Vec<_> = command.get_args().collect();
            if select_mode {
                assert_eq!(args, ["-a", path.as_str(), "codex://new?mode=codex"]);
            } else {
                assert_eq!(args, [path.as_str()]);
            }
        }
    }

    #[test]
    fn detected_main_processes_resolve_to_their_own_application_bundles() {
        let sys = system();
        for client in [Client::Claude, Client::Codex] {
            let found = client.detect(&sys);
            println!(
                "{} installed={} running={}",
                client.name(),
                found.exists,
                found.is_running
            );
            if found.exists {
                let path = PathBuf::from(&found.path);
                assert_eq!(client.bundle(&path), Some(path));
            }
            assert_eq!(found.is_running, client.running(&sys).is_some());
        }
    }

    #[test]
    fn only_the_intended_application_bundle_can_be_opened() {
        let dir = tempfile::tempdir().unwrap();
        for (name, identifier, client) in [
            ("Codex", "com.openai.codex", Some(Client::Codex)),
            ("ChatGPT", "com.openai.codex", Some(Client::Codex)),
            ("Old ChatGPT", "com.openai.chat", None),
            (
                "Claude",
                "com.anthropic.claudefordesktop",
                Some(Client::Claude),
            ),
            ("Claude Code", "com.anthropic.claudefordesktop.helper", None),
        ] {
            let bundle = dir.path().join(format!("{name}.app"));
            let main = bundle.join("Contents/MacOS").join(name);
            std::fs::create_dir_all(main.parent().unwrap()).unwrap();
            std::fs::write(&main, "").unwrap();
            let mut info = plist::Dictionary::new();
            info.insert("CFBundleIdentifier".into(), identifier.into());
            info.insert("CFBundleExecutable".into(), name.into());
            plist::Value::Dictionary(info)
                .to_file_binary(bundle.join("Contents/Info.plist"))
                .unwrap();
            for candidate in [Client::Claude, Client::Codex] {
                let expected = (Some(candidate) == client).then_some(bundle.clone());
                assert_eq!(candidate.bundle(&main), expected);
                assert_eq!(candidate.bundle(&bundle), expected);
                assert_eq!(
                    candidate.bundle(&bundle.join("Contents/Resources/codex")),
                    None
                );
            }
        }
        assert!(Client::Codex
            .bundle(Path::new("/usr/local/bin/codex"))
            .is_none());
    }
}

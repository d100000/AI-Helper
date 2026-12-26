use crate::update_trust;
use crate::updater::{create_client, UpdateDownloadEvent, UpdateInfo};
use serde::Deserialize;
use std::{os::unix::fs::MetadataExt, path::Path, time::Duration};
use tauri_plugin_updater::{Update, UpdaterExt};

const RELEASES: &str = "https://github.com/d100000/AI-Helper/releases";
const RELEASES_API: &str = "https://api.github.com/repos/d100000/AI-Helper/releases";
const PUBLIC_KEY: &str = include_str!("../macos-updater.pub");

// The UI only names a version. The updater and its verified bytes never leave Rust.
struct VerifiedPackage {
    update: Update,
    bytes: Vec<u8>,
}

impl VerifiedPackage {
    fn install(&self, bundle: &Path, automatic: bool) -> Result<bool, String> {
        if automatic && !can_install_automatically(bundle) {
            return Ok(false);
        }
        self.update
            .install(&self.bytes)
            .map_err(|e| format!("安装 macOS 更新失败：{e}"))?;
        Ok(true)
    }
}

enum UpdateState<T> {
    Empty,
    Ready { version: String, package: T },
    Installed(String),
}

static UPDATE_STATE: tokio::sync::Mutex<UpdateState<Box<VerifiedPackage>>> =
    tokio::sync::Mutex::const_new(UpdateState::Empty);

// Tauri moves the old bundle aside before moving its replacement into place.
// Only that installation task can delay Quit. A download must never hold up exit.
#[derive(Default)]
struct ExitGate {
    installing: bool,
    quit_code: Option<i32>,
}

static EXIT_GATE: std::sync::Mutex<ExitGate> = std::sync::Mutex::new(ExitGate {
    installing: false,
    quit_code: None,
});

impl ExitGate {
    fn begin_install(&mut self) -> Result<(), String> {
        if self.quit_code.is_some() {
            return Err("应用正在退出，已取消安装".into());
        }
        if self.installing {
            return Err("已有更新正在安装".into());
        }
        self.installing = true;
        Ok(())
    }

    fn request_exit(&mut self, code: Option<i32>) -> bool {
        self.quit_code.get_or_insert(code.unwrap_or_default());
        self.installing
    }

    fn finish_install(&mut self) -> Option<i32> {
        self.installing = false;
        self.quit_code
    }
}

pub fn defer_exit(code: Option<i32>) -> bool {
    EXIT_GATE.lock().unwrap().request_exit(code)
}

impl<T> UpdateState<T> {
    fn ready(&self, expected: &str) -> Result<Option<&T>, String> {
        match self {
            Self::Installed(_) => Err("已安装更新，请重新启动应用".into()),
            Self::Ready { version, package } if version == expected => Ok(Some(package)),
            _ => Ok(None),
        }
    }

    fn install(
        &mut self,
        expected: &str,
        apply: impl FnOnce(&T) -> Result<bool, String>,
    ) -> Result<bool, String> {
        let package = self
            .ready(expected)?
            .ok_or("没有该版本已验证的更新包，请重新检查更新")?;
        if !apply(package)? {
            return Ok(false);
        }
        *self = Self::Installed(expected.to_owned());
        Ok(true)
    }
}

type Build = ((u64, u64, u64), u64);

fn parse_tag(tag: &str) -> Option<Build> {
    let (version, revision) = tag.strip_prefix('v')?.split_once("-macos.")?;
    fn number(component: &str) -> Option<u64> {
        if !component.bytes().all(|b| b.is_ascii_digit())
            || (component.starts_with('0') && component.len() > 1)
        {
            return None;
        }
        component.parse().ok()
    }
    let mut parts = version.split('.');
    let base = (
        number(parts.next()?)?,
        number(parts.next()?)?,
        number(parts.next()?)?,
    );
    parts.next().is_none().then_some((base, number(revision)?))
}

fn current_tag() -> &'static str {
    // The release packager verifies this exact delimited marker in the final
    // executable. Keep it intact even when the linker optimizes string slices.
    std::hint::black_box(env!("AI_HELPER_FORK_BUILD"))
        .strip_prefix("AI_HELPER_FORK_BUILD[")
        .and_then(|tag| tag.strip_suffix(']'))
        .expect("build.rs generates the embedded release tag")
}

fn asset_arch(platform: &str) -> Result<&'static str, String> {
    match platform {
        "darwin-aarch64" => Ok("aarch64"),
        "darwin-x86_64" => Ok("x64"),
        _ => Err("此架构暂不支持 macOS 更新".into()),
    }
}

fn installed_bundle(executable: &Path) -> bool {
    // A mounted installer and a translocated app are not persistent install targets.
    if executable.starts_with("/Volumes")
        || executable.iter().any(|part| part == "AppTranslocation")
    {
        return false;
    }
    let Some(macos) = executable.parent() else {
        return false;
    };
    let Some(contents) = macos.parent() else {
        return false;
    };
    macos.ends_with("MacOS")
        && contents.ends_with("Contents")
        && contents
            .parent()
            .and_then(Path::extension)
            .is_some_and(|ext| ext == "app")
}

fn can_install_automatically(bundle: &Path) -> bool {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};

    // Darwin sys/unistd.h. Account for directory ACLs as well as mode bits.
    const WRITE_SEARCH: i32 = 3; // W_OK | X_OK
    const DELETE: i32 = 1 << 12;
    const ADD_AND_REMOVE_CHILD: i32 = (1 << 13) | (1 << 14);
    unsafe extern "C" {
        fn access(path: *const std::ffi::c_char, mode: i32) -> i32;
        fn geteuid() -> u32;
    }
    fn permitted(path: &Path, mode: i32) -> bool {
        let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: the NUL-terminated path stays live for both access calls.
        unsafe { access(path.as_ptr(), WRITE_SEARCH) == 0 && access(path.as_ptr(), mode) == 0 }
    }

    let Some(parent) = bundle.parent() else {
        return false;
    };
    let (Ok(app), Ok(dir), Ok(tmp)) = (
        bundle.symlink_metadata(),
        parent.symlink_metadata(),
        std::env::temp_dir().metadata(),
    ) else {
        return false;
    };
    // Tauri moves the old bundle into a temporary directory. Never start this
    // automatically for another user's bundle, a read-only path or across volumes.
    app.is_dir()
        && dir.is_dir()
        && app.dev() == tmp.dev()
        && app.dev() == dir.dev()
        && !app.permissions().readonly()
        && !dir.permissions().readonly()
        // SAFETY: geteuid has no arguments or preconditions.
        && app.uid() == unsafe { geteuid() }
        && permitted(parent, ADD_AND_REMOVE_CHILD)
        && permitted(bundle, DELETE)
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    published_at: Option<String>,
    assets: Vec<Asset>,
}

impl Release {
    fn has(&self, name: &str) -> bool {
        self.assets
            .iter()
            .any(|asset| asset.state == "uploaded" && asset.name == name)
    }

    fn archive_name(&self, arch: &str) -> String {
        format!("AI-Helper-{}-macOS-{arch}.app.tar.gz", self.tag_name)
    }

    fn asset_url(&self, name: &str) -> String {
        format!("{RELEASES}/download/{}/{name}", self.tag_name)
    }

    fn has_updater(&self, arch: &str) -> bool {
        self.has("latest.json") && self.has("latest.json.sig") && self.has(&self.archive_name(arch))
    }

    fn has_dmg(&self, arch: &str) -> bool {
        self.has("SHA256SUMS.txt")
            && self.has(&format!("AI-Helper-{}-macOS-{arch}.dmg", self.tag_name))
    }
}

fn newest(releases: impl IntoIterator<Item = Release>, arch: &str) -> Option<(Build, Release)> {
    releases
        .into_iter()
        .filter(|release| !release.draft && !release.prerelease)
        .filter_map(|release| Some((parse_tag(&release.tag_name)?, release)))
        .filter(|(_, release)| release.has_dmg(arch) || release.has_updater(arch))
        .max_by_key(|(version, _)| *version)
}

async fn latest_release(client: &reqwest::Client, arch: &str) -> Result<Option<Release>, String> {
    let mut best = None;
    for page in 1u32.. {
        let response = client
            .get(RELEASES_API)
            .query(&[("per_page", 100), ("page", page)])
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| format!("无法从 GitHub 获取 macOS 版本：{e}"))?;
        let has_next = response
            .headers()
            .get(reqwest::header::LINK)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|link| link.contains("rel=\"next\""));
        let releases: Vec<Release> = response
            .json()
            .await
            .map_err(|e| format!("无法读取 GitHub 发行列表：{e}"))?;
        if let Some(candidate) = newest(releases, arch) {
            if best
                .as_ref()
                .is_none_or(|(version, _)| candidate.0 > *version)
            {
                best = Some(candidate);
            }
        }
        if !has_next {
            break;
        }
    }
    Ok(best.map(|(_, release)| release))
}

async fn read_metadata(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let mut response = client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| format!("无法下载 macOS 更新清单或签名：{e}"))?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > 1024 * 1024 {
            return Err("更新清单验证失败：清单或签名过大".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

struct VerifiedArtifact {
    manifest_url: String,
    url: String,
    signature: String,
}

async fn verified_artifact(
    client: &reqwest::Client,
    release: &Release,
    platform: &str,
) -> Result<VerifiedArtifact, String> {
    let manifest_url = release.asset_url("latest.json");
    let signature_url = release.asset_url("latest.json.sig");
    let (bytes, detached) = tokio::try_join!(
        read_metadata(client, &manifest_url),
        read_metadata(client, &signature_url)
    )?;
    let artifact_url = release.asset_url(&release.archive_name(asset_arch(platform)?));
    verify_manifest(
        &bytes,
        &detached,
        PUBLIC_KEY,
        &release.tag_name[1..],
        platform,
        manifest_url,
        artifact_url,
    )
    .map_err(|error| format!("更新清单验证失败：{error}"))
}

fn verify_manifest(
    bytes: &[u8],
    detached: &[u8],
    public_key: &str,
    version: &str,
    platform: &str,
    manifest_url: String,
    url: String,
) -> Result<VerifiedArtifact, String> {
    let detached = std::str::from_utf8(detached).map_err(|e| e.to_string())?;
    update_trust::verify_minisign(bytes, detached, public_key.trim())
        .map_err(|e| format!("macOS 更新清单签名验证失败：{e}"))?;
    let manifest: tauri_plugin_updater::RemoteRelease =
        serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let tauri_plugin_updater::RemoteReleaseInner::Static { mut platforms } = manifest.data else {
        return Err("macOS 更新清单缺少架构信息".into());
    };
    let artifact = platforms
        .remove(platform)
        .ok_or("macOS 更新清单缺少当前架构")?;
    if manifest.version.to_string() != version || artifact.url.as_str() != url {
        return Err("macOS 更新清单与发行标签、架构或下载地址不匹配".into());
    }
    let signature = artifact.signature;
    if signature.trim().is_empty() {
        return Err("macOS 更新包缺少签名".into());
    }
    Ok(VerifiedArtifact {
        manifest_url,
        url,
        signature,
    })
}

fn current_info() -> UpdateInfo {
    let current = current_tag();
    UpdateInfo {
        current_version: current[1..].into(),
        latest_version: current[1..].into(),
        has_update: false,
        download_url: RELEASES.into(),
        release_notes: String::new(),
        published_at: String::new(),
        source: Some("macos_github".into()),
        proxy_url: None,
        candidate_mirrors: Vec::new(),
        manifest_verified: false,
    }
}

async fn resolve() -> Result<(UpdateInfo, Option<VerifiedArtifact>), String> {
    let platform = update_trust::current_platform_key();
    let arch = asset_arch(platform)?;
    let client = create_client(Duration::from_secs(15))?;
    let mut info = current_info();
    let Some(release) = latest_release(&client, arch).await? else {
        info.source = Some("macos_no_package".into());
        return Ok((info, None));
    };
    if parse_tag(&release.tag_name) <= parse_tag(current_tag()) {
        return Ok((info, None));
    }
    let bundled = tauri::utils::platform::current_exe().is_ok_and(|exe| installed_bundle(&exe));
    let artifact = if release.has_updater(arch) && bundled {
        Some(verified_artifact(&client, &release, platform).await?)
    } else {
        None
    };
    info.has_update = true;
    info.latest_version = release.tag_name[1..].into();
    info.download_url = format!("{RELEASES}/tag/{}", release.tag_name);
    info.release_notes = release.body.unwrap_or_default();
    info.published_at = release.published_at.unwrap_or_default();
    info.manifest_verified = artifact.is_some();
    if artifact.is_none() {
        info.source = Some("notify_only".into());
    }
    Ok((info, artifact))
}

pub async fn check() -> Result<UpdateInfo, String> {
    // A WebView reload does not restart the native process. Restore the restart
    // action without a network request or a second installation.
    if let UpdateState::Installed(version) = &*UPDATE_STATE.lock().await {
        return Ok(UpdateInfo {
            latest_version: version.clone(),
            has_update: true,
            source: Some("macos_installed".into()),
            manifest_verified: true,
            ..current_info()
        });
    }
    resolve().await.map(|(info, _)| info)
}

// The in-app toast may expire while the window is hidden in the menu bar.
// Notify only after a fresh, verified download. Reusing the same package is silent.
fn notify_background_download(app: &tauri::AppHandle, version: &str) {
    use tauri::Manager;
    use tauri_plugin_notification::NotificationExt;

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false) {
        return;
    }
    if let Err(error) = app
        .notification()
        .builder()
        .title(format!("AI Helper v{version} 已下载并验证"))
        .body("打开 AI Helper 即可查看更新状态。")
        .show()
    {
        log::warn!("发送更新提醒失败: {error}");
    }
}

pub async fn prepare(
    app: tauri::AppHandle,
    expected_version: String,
    on_event: tauri::ipc::Channel<UpdateDownloadEvent>,
) -> Result<(), String> {
    let mut state = UPDATE_STATE.lock().await;
    if state.ready(&expected_version)?.is_some() {
        let _ = on_event.send(UpdateDownloadEvent::Finished);
        return Ok(());
    }
    let (info, artifact) = resolve().await?;
    let artifact = artifact
        .filter(|_| info.latest_version == expected_version)
        .ok_or("此版本没有可用的已验证更新包，请重新检查更新")?;

    let builder = app
        .updater_builder()
        .pubkey(PUBLIC_KEY.trim())
        .target(update_trust::current_platform_key());
    let package = download_verified(builder, artifact, &expected_version, |event| {
        let _ = on_event.send(event);
    })
    .await?;
    *state = UpdateState::Ready {
        version: expected_version,
        package: Box::new(package),
    };
    drop(state);
    let _ = on_event.send(UpdateDownloadEvent::Finished);
    notify_background_download(&app, &info.latest_version);
    Ok(())
}

pub async fn install(
    app: tauri::AppHandle,
    expected_version: String,
    automatic: bool,
) -> Result<bool, String> {
    let mut state = UPDATE_STATE
        .try_lock()
        .map_err(|_| "已有更新正在下载或安装")?;
    // Hold the lock in the worker itself, even if the requesting webview closes.
    EXIT_GATE.lock().unwrap().begin_install()?;
    let result = tokio::task::spawn_blocking(move || {
        state.install(&expected_version, |package| {
            let executable = tauri::utils::platform::current_exe()
                .map_err(|_| "无法确定应用位置，请移至应用程序文件夹后再更新")?;
            if !installed_bundle(&executable) || !executable.is_file() {
                return Err("请将 AI Helper 移至应用程序文件夹并重新启动后再更新".into());
            }
            let bundle = tauri_plugin_updater::extract_path_from_executable(&executable)
                .map_err(|e| e.to_string())?;
            package.install(&bundle, automatic)
        })
    })
    .await;
    let quit_code = EXIT_GATE.lock().unwrap().finish_install();
    if let Some(code) = quit_code {
        app.exit(code);
    }
    result.map_err(|e| e.to_string())?
}

async fn download_verified(
    builder: tauri_plugin_updater::UpdaterBuilder,
    artifact: VerifiedArtifact,
    expected_version: &str,
    mut notify: impl FnMut(UpdateDownloadEvent),
) -> Result<VerifiedPackage, String> {
    // Tauri checks its manifest again. Bind the package it selects to the signature,
    // repository URL and version we just authenticated before downloading any bytes.
    let target_version = expected_version.to_owned();
    let updater = builder
        .endpoints(vec![artifact
            .manifest_url
            .parse()
            .map_err(|e| format!("无效的更新地址：{e}"))?])
        .map_err(|e| e.to_string())?
        .version_comparator(move |_, release| release.version.to_string() == target_version)
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let mut update = updater
        .check()
        .await
        .map_err(|e| match e {
            tauri_plugin_updater::Error::Serialization(_)
            | tauri_plugin_updater::Error::Semver(_)
            | tauri_plugin_updater::Error::TargetNotFound(_)
            | tauri_plugin_updater::Error::TargetsNotFound(_) => format!("更新清单验证失败：{e}"),
            _ => e.to_string(),
        })?
        .ok_or("更新清单验证失败：更新清单已失效")?;
    if update.version != expected_version
        || update.download_url.as_str() != artifact.url
        || update.signature != artifact.signature
    {
        return Err("更新清单验证失败：更新信息已变化，请重新检查更新".into());
    }
    update.timeout = Some(Duration::from_secs(30 * 60));
    let mut downloaded = 0;
    let bytes = update
        .download(
            |chunk, total| {
                if downloaded == 0 {
                    notify(UpdateDownloadEvent::Started {
                        content_length: total,
                        source: "GitHub · d100000/AI-Helper".into(),
                    });
                }
                downloaded += chunk as u64;
                notify(UpdateDownloadEvent::Progress {
                    chunk_length: chunk,
                    downloaded,
                    total_bytes: total.unwrap_or(0),
                });
            },
            || {},
        )
        .await
        .map_err(|e| format!("下载或验证 macOS 更新包失败：{e}"))?;
    Ok(VerifiedPackage { update, bytes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, arch: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            body: None,
            published_at: None,
            assets: [
                format!("AI-Helper-{tag}-macOS-{arch}.dmg"),
                "SHA256SUMS.txt".into(),
            ]
            .into_iter()
            .map(|name| Asset {
                name,
                state: "uploaded".into(),
            })
            .collect(),
        }
    }

    #[test]
    fn compares_fork_revisions_and_validates_the_entire_tag() {
        assert!(parse_tag("v1.0.88-macos.10") > parse_tag("v1.0.88-macos.9"));
        assert!(parse_tag("v1.0.89-macos.1") > parse_tag("v1.0.88-macos.10"));
        for invalid in [
            "v1.0.88",
            "1.0.88-macos.1",
            "v1.0-macos.1",
            "v1.0.88-macos.+2",
            "v1.0.88-macos.02",
            "v1.0.88-macos.",
            "v1.0.88-macos.1/foo",
        ] {
            assert!(parse_tag(invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn selects_only_installable_releases_for_the_target_architecture() {
        let mut draft = release("v1.0.89-macos.1", "aarch64");
        draft.draft = true;
        let mut prerelease = release("v1.0.89-macos.2", "aarch64");
        prerelease.prerelease = true;
        let mut incomplete = release("v1.0.89-macos.3", "aarch64");
        incomplete.assets[0].state = "starter".into();
        let releases = [
            draft,
            prerelease,
            incomplete,
            release("v1.0.89-macos.4", "x64"),
            release("v1.0.90", "aarch64"),
            release("v1.0.88-macos.2", "aarch64"),
        ];
        let (_, matched) = newest(releases, "aarch64").unwrap();
        assert_eq!(matched.tag_name, "v1.0.88-macos.2");
        assert!(!matched.has_updater("aarch64"));
        assert!(newest([matched], "x64").is_none());
        let mut signed = release("v1.0.89-macos.1", "x64");
        signed.assets = [
            "latest.json".to_owned(),
            "latest.json.sig".to_owned(),
            signed.archive_name("x64"),
        ]
        .into_iter()
        .map(|name| Asset {
            name,
            state: "uploaded".into(),
        })
        .collect();
        assert!(signed.has_updater(asset_arch("darwin-x86_64").unwrap()));
        assert!(!signed.has_updater(asset_arch("darwin-aarch64").unwrap()));
        assert!(newest([signed], "x64").is_some());
    }

    #[test]
    fn only_installed_app_bundles_can_be_replaced() {
        assert!(installed_bundle(Path::new(
            "/tmp/AI Helper.app/Contents/MacOS/ai-helper"
        )));
        assert!(!installed_bundle(Path::new(
            "/tmp/ai-helper/target/debug/ai-helper"
        )));
        assert!(!installed_bundle(Path::new(
            "/tmp/target/Contents/MacOS/ai-helper"
        )));
        assert!(!installed_bundle(Path::new(
            "/Volumes/AI Helper/AI Helper.app/Contents/MacOS/ai-helper"
        )));
        assert!(!installed_bundle(Path::new(
            "/private/var/folders/x/AppTranslocation/y/d/AI Helper.app/Contents/MacOS/ai-helper"
        )));
    }

    #[test]
    fn quit_only_waits_for_installation_and_preserves_the_exit_code() {
        let mut gate = ExitGate::default();
        assert!(!gate.request_exit(None));
        assert!(gate.begin_install().is_err());

        let mut gate = ExitGate::default();
        gate.begin_install().unwrap();
        assert!(gate.begin_install().is_err());
        assert_eq!(gate.finish_install(), None);
        gate.begin_install().unwrap();
        assert!(gate.request_exit(Some(42)));
        assert!(gate.request_exit(None));
        assert_eq!(gate.finish_install(), Some(42));
        assert!(!gate.request_exit(Some(42)));
        assert!(gate.begin_install().is_err());
    }

    #[test]
    fn staged_update_is_version_bound_and_consumed_only_after_installation() {
        let mut state = UpdateState::Empty;
        let version = "1.0.94-macos.3";
        assert!(state
            .install(version, |_| panic!("nothing prepared"))
            .is_err());
        state = UpdateState::Ready {
            version: version.into(),
            package: vec![1, 2, 3],
        };
        assert!(state
            .install("1.0.94-macos.2", |_| panic!("different version"))
            .is_err());
        assert!(!state.install(version, |_| Ok(false)).unwrap());
        assert!(state.install(version, |_| Err("cancelled".into())).is_err());
        assert_eq!(state.ready(version).unwrap().unwrap(), &[1, 2, 3]);
        assert!(state.install(version, |_| Ok(true)).unwrap());
        assert!(state
            .install(version, |_| panic!("already installed"))
            .is_err());
        assert!(state.ready(version).is_err());
    }

    #[test]
    fn automatic_updates_require_a_writable_bundle_and_parent() {
        use std::{fs, os::unix::fs::PermissionsExt};

        let temp = tempfile::tempdir().unwrap();
        let bundle = temp.path().join("Example.app");
        assert!(!can_install_automatically(&bundle));
        fs::create_dir(&bundle).unwrap();
        assert!(can_install_automatically(&bundle));
        for path in [bundle.as_path(), temp.path()] {
            let original = path.metadata().unwrap().permissions();
            fs::set_permissions(path, fs::Permissions::from_mode(0o555)).unwrap();
            let allowed = can_install_automatically(&bundle);
            fs::set_permissions(path, original).unwrap();
            assert!(!allowed);
        }
        let link = temp.path().join("Link.app");
        std::os::unix::fs::symlink(&bundle, &link).unwrap();
        assert!(!can_install_automatically(&link));
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    #[ignore = "requires macOS and the locked pnpm Tauri CLI"]
    async fn signed_bundle_update_with_local_release() {
        use axum::{routing::get, Router};
        use std::{fs, os::unix::fs::PermissionsExt, process::Command};
        use tauri::test::{mock_builder, mock_context, noop_assets};

        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let current = base.join("Installed.app/Contents/MacOS/agent");
        let source = base.join("source/Installed.app/Contents/MacOS/agent");
        for (path, version) in [(&current, "old"), (&source, "new")] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, version).unwrap();
        }
        let archive = base.join("update.tar.gz");
        assert!(Command::new("/usr/bin/tar")
            .env("COPYFILE_DISABLE", "1")
            .args([
                "--no-mac-metadata",
                "--no-xattrs",
                "--no-acls",
                "--no-fflags"
            ])
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(base.join("source"))
            .arg("Installed.app")
            .status()
            .unwrap()
            .success());

        let cli =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/@tauri-apps/cli/tauri.js");
        let key = base.join("fixture.key");
        let signer = |args: &[&str]| {
            let result = Command::new("node")
                .arg(&cli)
                .arg("signer")
                .args(args)
                .env_remove("TAURI_PRIVATE_KEY")
                .env_remove("TAURI_SIGNING_PRIVATE_KEY")
                .env("TAURI_PRIVATE_KEY_PATH", &key)
                .env("TAURI_PRIVATE_KEY_PASSWORD", "fixture-only")
                .output()
                .unwrap();
            assert!(result.status.success(), "fixture signer failed");
        };
        signer(&[
            "generate",
            "--write-keys",
            key.to_str().unwrap(),
            "--password",
            "fixture-only",
            "--ci",
        ]);
        signer(&["sign", archive.to_str().unwrap()]);
        let key = fs::read_to_string(base.join("fixture.key.pub")).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let manifest_url = format!("{origin}/latest.json");
        let url = format!("{origin}/update.tar.gz");
        let version = "1.0.89-macos.2";
        let platform = update_trust::current_platform_key();
        let manifest = serde_json::json!({"version": version, "platforms": { (platform): {
            "url": url, "signature": fs::read_to_string(base.join("update.tar.gz.sig")).unwrap().trim(),
        }}});
        let manifest_path = base.join("latest.json");
        let bytes = serde_json::to_vec(&manifest).unwrap();
        fs::write(&manifest_path, &bytes).unwrap();
        signer(&["sign", manifest_path.to_str().unwrap()]);
        let signature = fs::read(base.join("latest.json.sig")).unwrap();
        let verified = || {
            verify_manifest(
                &bytes,
                &signature,
                &key,
                version,
                platform,
                manifest_url.clone(),
                url.clone(),
            )
            .unwrap()
        };
        assert!(verify_manifest(
            b"{}",
            &signature,
            &key,
            version,
            platform,
            manifest_url.clone(),
            url.clone()
        )
        .is_err());
        assert!(verify_manifest(
            &bytes,
            &signature,
            &key,
            "99.0.0-macos.1",
            platform,
            manifest_url.clone(),
            url.clone()
        )
        .is_err());

        let served_archive = archive.clone();
        let served_manifest = manifest_path.clone();
        let server = Router::new()
            .route(
                "/latest.json",
                get(move || async move { fs::read(&served_manifest).unwrap() }),
            )
            .route(
                "/update.tar.gz",
                get(move || async move { fs::read(&served_archive).unwrap() }),
            );
        let server = tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
        let mut context = mock_context(noop_assets());
        context.config_mut().plugins.0.insert(
            "updater".into(),
            serde_json::json!({
                "dangerousInsecureTransportProtocol": true, "pubkey": key.trim()
            }),
        );
        let app = mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap();
        let builder = || {
            app.updater_builder()
                .target(platform)
                .no_proxy()
                .executable_path(&current)
        };
        let original = fs::read(&archive).unwrap();
        fs::write(&archive, b"incorrect signed payload").unwrap();
        assert!(download_verified(builder(), verified(), version, |_| {})
            .await
            .is_err());
        assert_eq!(fs::read_to_string(&current).unwrap(), "old");
        fs::write(&archive, &original).unwrap();
        let mut changed = manifest.clone();
        changed["platforms"][platform]["signature"] = "changed-after-verification".into();
        fs::write(&manifest_path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(download_verified(builder(), verified(), version, |_| {})
            .await
            .err()
            .unwrap()
            .contains("更新信息已变化"));
        assert_eq!(fs::read_to_string(&current).unwrap(), "old");
        fs::write(&manifest_path, &bytes).unwrap();
        let package = download_verified(builder(), verified(), version, |_| {})
            .await
            .unwrap();
        let automatic = download_verified(builder(), verified(), version, |_| {})
            .await
            .unwrap();
        server.abort();
        let _ = server.await;
        assert_eq!(fs::read_to_string(&current).unwrap(), "old");
        let mut state = UpdateState::Ready {
            version: version.to_owned(),
            package,
        };
        let bundle = base.join("Installed.app");
        let writable = bundle.metadata().unwrap().permissions();
        fs::set_permissions(&bundle, fs::Permissions::from_mode(0o555)).unwrap();
        assert!(!state
            .install(version, |p| p.install(&bundle, true))
            .unwrap());
        assert_eq!(fs::read_to_string(&current).unwrap(), "old");
        fs::set_permissions(&bundle, writable).unwrap();
        assert!(state
            .install(version, |p| p.install(&bundle, false))
            .unwrap());
        assert_eq!(fs::read_to_string(&current).unwrap(), "new");

        // Simulate a separate run with a writable app. No server is available now.
        fs::write(&current, "old").unwrap();
        assert!(automatic.install(&bundle, true).unwrap());
        assert_eq!(fs::read_to_string(&current).unwrap(), "new");
    }
}

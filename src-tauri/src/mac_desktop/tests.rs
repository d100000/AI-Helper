use super::*;
use crate::secret_storage::test_support::TestScope;
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::{symlink, MetadataExt},
};

const URL: &str = "https://api.bob-api.com/";
const CODEX: &str = "https://api.bob-api.com/v1";
const FIRST: &str = "sk-fake-desktop-first";
const SECOND: &str = "sk-fake-desktop-second";
const LIBRARY: &str = "Library/Application Support/Claude-3p/configLibrary";
const ACCOUNT: i64 = 42;

fn fixture(client: Client, f: impl FnOnce(&Context)) {
    let root = tempfile::tempdir().unwrap();
    let _secrets = TestScope::new().enter();
    let cx = Context {
        client,
        home: root.path().to_owned(),
        exe: PathBuf::from("/Applications/AI Helper.app/Contents/MacOS/ai-helper"),
    };
    for key in [FIRST, SECOND] {
        crate::credential_policy::register_managed_key(key);
    }
    reset::with_test_state_path(&cx.home.join(".ai-helper/baseline.json"), || f(&cx));
}

fn json_at(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn undo_id(cx: &Context) -> String {
    cx.history().unwrap().1.undo.unwrap().revision
}

fn entry(cx: &Context) -> Entry {
    cx.history().unwrap().1.entry.unwrap()
}

fn active(cx: &Context) -> PathBuf {
    let lib = cx.home.join(LIBRARY);
    let index = json_at(lib.join("_meta.json"));
    lib.join(format!("{}.json", index["appliedId"].as_str().unwrap()))
}

#[test]
fn claude_preserves_other_profiles_and_settings_and_uses_a_scoped_credential() {
    fixture(Client::Claude, |cx| {
        let lib = cx.home.join(LIBRARY);
        let index = lib.join("_meta.json");
        fs::create_dir_all(&lib).unwrap();
        let original = random_id().unwrap();
        let other = lib.join(format!("{original}.json"));
        let original_meta = json!({"appliedId":original, "future": true,
            "entries":[{"id":original,"name":"其它","unknown":"保留"}]});
        fs::write(&index, original_meta.to_string()).unwrap();
        fs::write(&other, "unrelated").unwrap();
        let user = br#"{"permissions":{"deny":["custom"]},"env":{"USER_SETTING":"keep"}}"#;
        fs::create_dir_all(cx.config().parent().unwrap()).unwrap();
        fs::write(cx.config(), user).unwrap();
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        let cli = json_at(cx.config());
        assert_eq!(cli["env"]["USER_SETTING"], "keep");
        assert_eq!(cli["permissions"]["deny"][0], "custom");
        assert_eq!(cli["env"]["ANTHROPIC_AUTH_TOKEN"], FIRST);
        let profile = active(cx);
        let app = json_at(&profile);
        assert_eq!(app["inferenceProvider"], "gateway");
        assert_eq!(app["inferenceGatewayBaseUrl"], "https://api.bob-api.com");
        assert_eq!(app["inferenceModels"][0], cli["env"]["ANTHROPIC_MODEL"]);
        assert_eq!(app["inferenceCredentialHelper"], cx.exe.to_str().unwrap());
        assert_eq!(app["inferenceCredentialKind"], "helper-script");
        let first = entry(cx);
        assert!(first.matches(cx, URL, FIRST, "claude-one"));
        assert_eq!(app["inferenceCredentialHelperArgs"][1], first.revision);
        assert_eq!(claude_app::credential(cx, &first.revision).unwrap(), FIRST);
        assert!(claude_app::credential(cx, "old").is_err());
        let paths = [
            &cx.config(),
            &profile,
            &index,
            &cx.receipt(),
            &safe_fs::backup_path(&cx.config()),
        ];
        let inodes = paths.map(|p| fs::metadata(p).unwrap().ino());
        let before = undo_id(cx);
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        assert_eq!(paths.map(|p| fs::metadata(p).unwrap().ino()), inodes);
        assert_eq!(before, undo_id(cx));
        cx.save(ACCOUNT, None, URL, SECOND, "claude-two").unwrap();
        assert_eq!(active(cx), profile);
        assert_eq!(json_at(&index)["entries"].as_array().unwrap().len(), 2);
        assert!(claude_app::credential(cx, &first.revision).is_err());
        assert_eq!(
            claude_app::credential(cx, &entry(cx).revision).unwrap(),
            SECOND
        );
        for p in [&cx.receipt(), &profile, &index] {
            let data = fs::read_to_string(p).unwrap();
            assert!(!data.contains(FIRST) && !data.contains(SECOND));
        }
        let revision = undo_id(cx);
        assert!(cx.undo(ACCOUNT, &before, None).is_err());
        assert!(cx.undo(ACCOUNT + 1, &revision, None).is_err());
        cx.undo(ACCOUNT, &revision, None).unwrap();
        assert!(cx.undo(ACCOUNT, &revision, None).is_err());
        assert_eq!(json_at(cx.config()), cli);
        assert_eq!(json_at(&profile), app);
        assert_eq!(claude_app::credential(cx, &first.revision).unwrap(), FIRST);
        cx.prepare_reset().unwrap().unwrap().commit().unwrap();
        assert_eq!(json_at(index), original_meta);
        assert!(!profile.exists() && !cx.receipt().exists());
        assert_eq!(fs::read_to_string(other).unwrap(), "unrelated");
    });
}

#[test]
fn undo_first_configuration_removes_only_new_files_and_keeps_onboarding_preferences() {
    fixture(Client::Claude, |cx| {
        let onboarding = cx.home.join(".claude.json");
        fs::write(&onboarding, r#"{"welcome":"keep"}"#).unwrap();
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        let file = active(cx);
        assert_eq!(json_at(&onboarding)["hasCompletedOnboarding"], true);
        cx.undo(ACCOUNT, &undo_id(cx), None).unwrap();
        assert!(!file.exists() && !cx.config().exists() && !cx.marker().exists());
        assert!(!cx.home.join(LIBRARY).join("_meta.json").exists());
        assert_eq!(json_at(&onboarding), json!({"welcome":"keep"}));
        assert!(cx.history().unwrap().1.undo.is_none());
    });
}

#[test]
fn claude_rejects_invalid_or_managed_libraries_without_touching_cli() {
    fixture(Client::Claude, |cx| {
        let library = cx.home.join(LIBRARY);
        fs::create_dir_all(&library).unwrap();
        for bad in [
            "{",
            r#"{"entries":[],"appliedId":"../../outside"}"#,
            r#"{"entries":[],"appliedId":"","hybridPointer":{"url":"managed"}}"#,
        ] {
            fs::write(library.join("_meta.json"), bad).unwrap();
            assert!(cx.save(ACCOUNT, None, URL, FIRST, "claude-one").is_err());
            assert!(!cx.config().exists() && !cx.receipt().exists());
            assert_eq!(fs::read_to_string(library.join("_meta.json")).unwrap(), bad);
        }
    });
}

#[test]
fn claude_late_failure_rolls_back_both_clients_and_existing_backup() {
    fixture(Client::Claude, |cx| {
        fs::create_dir_all(cx.config().parent().unwrap()).unwrap();
        let bak = safe_fs::backup_path(&cx.config());
        fs::write(cx.config(), "{}").unwrap();
        fs::write(&bak, "older").unwrap();
        fs::write(cx.home.join(".claude.json"), "invalid").unwrap();
        assert!(cx.save(ACCOUNT, None, URL, FIRST, "claude-one").is_err());
        assert!(!cx.receipt().exists() && !cx.marker().exists());
        assert_eq!(fs::read_to_string(cx.config()).unwrap(), "{}");
        assert_eq!(fs::read_to_string(&bak).unwrap(), "older");
        assert_eq!(fs::read_dir(cx.home.join(LIBRARY)).unwrap().count(), 0);
        fs::remove_file(&bak).unwrap();
        symlink(cx.home.join(".claude.json"), &bak).unwrap();
        assert!(cx.save(ACCOUNT, None, URL, FIRST, "claude-one").is_err());
        assert_eq!(
            fs::read_to_string(cx.home.join(".claude.json")).unwrap(),
            "invalid"
        );
    });
}

#[test]
fn undo_and_credential_refuse_external_changes() {
    fixture(Client::Claude, |cx| {
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        let profile = active(cx);
        let id = entry(cx).revision;
        let expected = fs::read(cx.config()).unwrap();
        let mut drift = json_at(cx.config());
        drift["env"]["ANTHROPIC_MODEL"] = json!("other");
        fs::write(cx.config(), drift.to_string()).unwrap();
        assert!(claude_app::credential(cx, &id).is_err());
        fs::write(cx.config(), "{}").unwrap();
        assert!(cx.undo(ACCOUNT, &undo_id(cx), None).is_err());
        assert!(claude_app::credential(cx, &id).is_err());
        fs::write(cx.config(), &expected).unwrap();
        fs::write(&profile, "{}").unwrap();
        assert!(cx.prepare_reset().is_err());
        assert!(claude_app::credential(cx, &id).is_err());
        assert!(cx.undo(ACCOUNT, &undo_id(cx), None).is_err());
        assert!(cx.save(ACCOUNT, None, URL, SECOND, "claude-two").is_err());
        assert_eq!(fs::read(cx.config()).unwrap(), expected);
        assert_eq!(fs::read_to_string(profile).unwrap(), "{}");
    });
}

#[test]
fn codex_switches_and_undo_restores_keychain_session_even_for_key_only_change() {
    fixture(Client::Codex, |cx| {
        cx.save(ACCOUNT, None, CODEX, FIRST, "gpt-test").unwrap();
        let raw = fs::read(cx.config()).unwrap();
        assert!(cx.login_matches(&raw, FIRST));
        let id = undo_id(cx);
        let inode = fs::metadata(cx.config()).unwrap().ino();
        cx.save(ACCOUNT, None, CODEX, FIRST, "gpt-test").unwrap();
        assert_eq!(undo_id(cx), id);
        assert_eq!(fs::metadata(cx.config()).unwrap().ino(), inode);
        cx.save(ACCOUNT, None, CODEX, SECOND, "gpt-test").unwrap();
        assert_ne!(undo_id(cx), id);
        assert_eq!(codex_login::current().unwrap(), SECOND);
        for p in [
            &cx.config(),
            &cx.receipt(),
            &cx.home.join(".ai-helper/chatgpt-login.ref"),
        ] {
            let data = fs::read_to_string(p).unwrap();
            assert!(!data.contains(FIRST) && !data.contains(SECOND));
        }
        cx.undo(ACCOUNT, &undo_id(cx), None).unwrap();
        assert_eq!(fs::read(cx.config()).unwrap(), raw);
        assert!(cx.login_matches(&raw, FIRST));
        assert_eq!(codex_login::current().unwrap(), FIRST);
    });
}

#[test]
fn codex_session_failure_rolls_back_files_and_does_not_consume_the_previous_undo() {
    fixture(Client::Codex, |cx| {
        let original_session = codex_login::current().unwrap();
        cx.save(ACCOUNT, None, CODEX, FIRST, "gpt-test").unwrap();
        let saved = fs::read(cx.config()).unwrap();
        let revision = undo_id(cx);
        assert!(cx
            .save(ACCOUNT, None, CODEX, "simulate-failure", "gpt-next")
            .is_err());
        assert_eq!(fs::read(cx.config()).unwrap(), saved);
        assert_eq!(undo_id(cx), revision);
        assert!(cx.login_matches(&saved, FIRST));
        assert!(!safe_fs::backup_path(&cx.config()).exists());
        cx.undo(ACCOUNT, &revision, None).unwrap();
        assert_eq!(codex_login::current().unwrap(), original_session);
        assert!(!cx.config().exists() && !cx.home.join(".ai-helper/chatgpt-login.ref").exists());
    });
}

#[test]
fn undo_preserves_explicit_onboarding_and_preferences_added_after_saving() {
    fixture(Client::Claude, |cx| {
        let state = cx.home.join(".claude.json");
        fs::write(&state, r#"{"hasCompletedOnboarding":false}"#).unwrap();
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        fs::write(
            &state,
            r#"{"hasCompletedOnboarding":true,"projects":{"new":"keep"}}"#,
        )
        .unwrap();
        cx.undo(ACCOUNT, &undo_id(cx), None).unwrap();
        assert_eq!(
            json_at(&state),
            json!({"hasCompletedOnboarding":false,"projects":{"new":"keep"}})
        );
    });
    fixture(Client::Claude, |cx| {
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        cx.undo(ACCOUNT, &undo_id(cx), None).unwrap();
        assert!(!cx.home.join(".claude.json").exists());
    });
}

#[test]
fn restore_keeps_a_new_user_selection_and_rejects_a_race() {
    fixture(Client::Claude, |cx| {
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        let profile = active(cx);
        let mut meta = json_at(cx.home.join(LIBRARY).join("_meta.json"));
        let new_id = random_id().unwrap();
        let new_file = cx.home.join(LIBRARY).join(format!("{new_id}.json"));
        fs::write(&new_file, "personal").unwrap();
        let index = cx.home.join(LIBRARY).join("_meta.json");
        let pending = cx.prepare_reset().unwrap().unwrap();
        meta["entries"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":new_id,"name":"Personal"}));
        meta["appliedId"] = json!(new_id);
        fs::write(&index, meta.to_string()).unwrap();
        assert!(pending.commit().is_err());
        assert!(cx.undo(ACCOUNT, &undo_id(cx), None).is_err());
        assert!(profile.exists() && cx.receipt().exists());
        cx.prepare_reset().unwrap().unwrap().commit().unwrap();
        assert_eq!(active(cx), new_file);
        assert_eq!(fs::read_to_string(new_file).unwrap(), "personal");
        assert!(!profile.exists() && !cx.receipt().exists());
    });
}

#[test]
fn reconfiguring_after_an_uninstall_does_not_revive_the_discarded_profile() {
    fixture(Client::Claude, |cx| {
        cx.save(ACCOUNT, None, URL, FIRST, "claude-one").unwrap();
        let old = active(cx);
        let lib = cx.home.join(LIBRARY);
        fs::remove_dir_all(&lib).unwrap();
        assert!(cx.undo(ACCOUNT, &undo_id(cx), None).is_err());
        cx.save(ACCOUNT, None, URL, SECOND, "claude-two").unwrap();
        assert_ne!(active(cx), old);
        cx.undo(ACCOUNT, &undo_id(cx), None).unwrap();
        assert!(!lib.join("_meta.json").exists() && !old.exists());
        assert_eq!(json_at(cx.config())["env"]["ANTHROPIC_AUTH_TOKEN"], FIRST);
    });
}

#[test]
fn rollback_never_overwrites_a_later_edit_or_a_changed_unchanged_input() {
    let temp = tempfile::tempdir().unwrap();
    let changed = temp.path().join("new-profile");
    let same = temp.path().join("unchanged-config");
    fs::write(&same, "original").unwrap();
    let mut files = Files::default();
    files
        .stage(&changed, None, Some(b"saved".to_vec()))
        .unwrap();
    files
        .stage(
            &same,
            Some(b"original".to_vec()),
            Some(b"original".to_vec()),
        )
        .unwrap();
    fs::write(&same, "external").unwrap();
    let err = files.commit().unwrap_err();
    fs::write(&changed, "newer").unwrap();
    assert!(matches!(
        files.rollback(err, Ok(())),
        AppError::Transaction { .. }
    ));
    assert_eq!(fs::read_to_string(changed).unwrap(), "newer");
    assert_eq!(fs::read_to_string(same).unwrap(), "external");
}

use super::*;

#[test]
fn old_config_seeds_one_compatible_output() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-migrate-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"prefix":"abc","video":{"fps":60,"bitrate_kbps":16000}}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    assert!(p.export.applied.is_none());
    assert_eq!(p.export.draft.outputs.len(), 1);
    let out = &p.export.draft.outputs[0];
    assert!(out.enabled && out.follow_source);
    assert_eq!((out.fps, out.encode.video_kbps), (60, 16_000));
    assert_eq!(out.encode.container, crate::core::export::Container::Mp4);
    assert_eq!(out.audio.mode, crate::core::export::AudioMode::Off);
    assert_eq!(out.file.prefix, "abc");
    assert_eq!(p.export.version, crate::core::export::VERSION);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn legacy_keys_migrate_then_save_projects_the_new_source() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-shortcut-migrate-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"prefix":"abc","keys":["Ctrl+Shift+S","Shift+Ctrl+R","not a shortcut","Ctrl+Shift+Space"],"enabled":[true,false,true,true]}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let mut loaded = Preferences::load();
    use crate::core::shortcuts::{Id, Origin};
    assert_eq!(
        loaded.shortcuts.binding(Id::Shot),
        crate::core::shortcuts::Binding::parse("ctrl+shift+s")
    );
    assert!(!loaded.shortcuts.get(Id::Record).enabled);
    assert_eq!(loaded.shortcuts.get(Id::Pause).key, None);
    assert_eq!(loaded.shortcuts.get(Id::Pause).origin, Origin::Custom);

    loaded.shortcuts.set(Id::Shot, None, Origin::Custom);
    loaded.save().unwrap();
    let raw: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("preferences.json")).unwrap()).unwrap();
    assert!(raw.get("shortcuts").is_some());
    assert_eq!(raw["keys"][0], "");
    let back = Preferences::load();
    assert_eq!(back.shortcuts.get(Id::Shot).key, None);
    assert_eq!(back.shortcuts.get(Id::Shot).origin, Origin::Custom);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unknown_shortcut_schema_falls_back_without_touching_the_file() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-shortcut-version-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let body = br#"{"prefix":"abc","shortcuts":{"version":99,"items":[{"id":"shot","key":null,"enabled":false,"scope":"global","origin":"custom"}]}}"#;
    std::fs::write(dir.join("preferences.json"), body).unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    assert_eq!(
        p.shortcuts.binding(crate::core::shortcuts::Id::Shot),
        crate::core::shortcuts::Binding::parse("ctrl+shift+s"),
        "an unknown schema runs on defaults"
    );
    assert_eq!(
        std::fs::read(dir.join("preferences.json")).unwrap(),
        body,
        "loading never rewrites the unknown file"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mode_defaults_to_photo_and_round_trips() {
    let p: Preferences = serde_json::from_str(r#"{"prefix":"abc"}"#).unwrap();
    assert_eq!(p.mode, Mode::Photo);
    let saved = Preferences {
        mode: Mode::Video,
        ..Default::default()
    };
    let back: Preferences = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert_eq!(back.mode, Mode::Video);
}

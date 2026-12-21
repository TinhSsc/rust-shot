use super::*;

#[test]
fn default_close_action_is_quit_for_new_install() {
    assert_eq!(Preferences::default().on_close, CloseAction::Quit);
}

#[test]
fn icon_visibility_helpers_map_each_option_to_taskbar_and_tray() {
    assert_eq!(
        (
            IconVisibility::Both.shows_taskbar(),
            IconVisibility::Both.shows_tray()
        ),
        (true, true)
    );
    assert_eq!(
        (
            IconVisibility::Taskbar.shows_taskbar(),
            IconVisibility::Taskbar.shows_tray()
        ),
        (true, false)
    );
    assert_eq!(
        (
            IconVisibility::Tray.shows_taskbar(),
            IconVisibility::Tray.shows_tray()
        ),
        (false, true)
    );
    assert_eq!(
        (
            IconVisibility::None.shows_taskbar(),
            IconVisibility::None.shows_tray()
        ),
        (false, false)
    );
}

#[test]
fn default_icon_visibility_is_both_for_new_install() {
    let p = Preferences::default();
    assert_eq!(p.icon_visibility, IconVisibility::Both);
    assert_eq!(p.on_close, CloseAction::Quit);
    assert!(p.always_on_top);
    assert!(!p.startup);
}

#[test]
fn legacy_profile_without_icon_visibility_migrates_to_tray_and_keeps_saved_choice() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-icon-migrate-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"schema_version":2,"on_close":"quit","always_on_top":false,"startup":true}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    assert_eq!(p.icon_visibility, IconVisibility::Tray);
    assert_eq!(p.on_close, CloseAction::Quit);
    assert!(!p.always_on_top);
    assert!(p.startup);
    for (raw, expected) in [
        ("both", IconVisibility::Both),
        ("taskbar", IconVisibility::Taskbar),
        ("tray", IconVisibility::Tray),
        ("none", IconVisibility::None),
    ] {
        std::fs::write(
            dir.join("preferences.json"),
            format!(r#"{{"schema_version":2,"icon_visibility":"{raw}"}}"#),
        )
        .unwrap();
        assert_eq!(Preferences::load().icon_visibility, expected);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn legacy_profile_without_on_close_migrates_to_hide_and_keeps_saved_choice() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-close-migrate-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"schema_version":1,"prefix":"abc"}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    assert_eq!(Preferences::load().on_close, CloseAction::Hide);
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"schema_version":2,"on_close":"quit"}"#,
    )
    .unwrap();
    assert_eq!(Preferences::load().on_close, CloseAction::Quit);
    let _ = std::fs::remove_dir_all(&dir);
}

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
    let raw_json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("preferences.json")).unwrap()).unwrap();
    assert!(raw_json.get("shortcuts").is_some());
    assert_eq!(raw_json["keys"][0], "");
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

#[test]
fn language_defaults_to_english_when_missing_and_round_trips() {
    let p: Preferences = serde_json::from_str(r#"{"prefix":"abc"}"#).unwrap();
    assert_eq!(p.lang, Language::En);
    assert_eq!(Preferences::default().lang, Language::En);
    assert_eq!(Language::default(), Language::En);
    let explicit: Preferences = serde_json::from_str(r#"{"lang":"Vi"}"#).unwrap();
    assert_eq!(explicit.lang, Language::Vi);
    let back: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back.lang, Language::En);
}

#[test]
fn portable_config_migrates_without_deleting_old_files() {
    let dir = std::env::temp_dir().join(format!("rust-shot-migrate-{}", std::process::id()));
    let legacy = dir.join("legacy");
    let current = dir.join("current");
    std::fs::create_dir_all(&legacy).unwrap();
    std::fs::create_dir_all(&current).unwrap();
    std::fs::write(legacy.join("preferences.json"), "legacy").unwrap();
    std::fs::write(legacy.join("history.json"), "[]").unwrap();
    std::fs::write(current.join("history.json"), "keep").unwrap();
    super::migrate::migrate_files_from(&legacy, &current);
    assert_eq!(
        std::fs::read_to_string(current.join("preferences.json")).unwrap(),
        "legacy"
    );
    assert_eq!(
        std::fs::read_to_string(current.join("history.json")).unwrap(),
        "keep"
    );
    assert_eq!(
        std::fs::read_to_string(legacy.join("preferences.json")).unwrap(),
        "legacy"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn schema_version_and_unknown_fields_roundtrip() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-schema-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"schema_version":2,"prefix":"abc","future_field":{"a":1},"effects":{"future_effect":true}}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let mut p = Preferences::load();
    assert_eq!(p.schema_version, SCHEMA_VERSION);
    assert!(p.load_issue.is_none());
    p.prefix = "changed".into();
    p.save().unwrap();
    let raw_json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("preferences.json")).unwrap()).unwrap();
    assert_eq!(raw_json["future_field"]["a"], 1);
    assert_eq!(raw_json["effects"]["future_effect"], true);
    assert_eq!(raw_json["schema_version"], SCHEMA_VERSION);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn newer_schema_is_read_only_and_keeps_file() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-newer-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let body = br#"{"schema_version":99,"prefix":"future"}"#;
    std::fs::write(dir.join("preferences.json"), body).unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    assert!(p.read_only);
    assert!(matches!(p.load_issue, Some(LoadIssue::NewerVersion(99))));
    assert!(p.save().is_err());
    assert_eq!(std::fs::read(dir.join("preferences.json")).unwrap(), body);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_config_falls_back_to_backup_and_preserves_corrupt_file() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-corrupt-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let good = Preferences {
        prefix: "good".into(),
        ..Default::default()
    };
    good.save().unwrap();
    good.save().unwrap();
    std::fs::write(dir.join("preferences.json"), b"{broken").unwrap();
    let p = Preferences::load();
    assert_eq!(p.prefix, "good");
    assert!(matches!(p.load_issue, Some(LoadIssue::CorruptRecovered)));
    let kept = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().contains("corrupt"));
    assert!(kept, "corrupt file must be preserved");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn migration_is_idempotent_and_maps_old_fields() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-migidem-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"prefix":"old","reduce_motion":true,"video":{"minimal":true,"fps":60},"effects":{"brightness":25}}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let first = Preferences::load();
    assert_eq!(first.motion, MotionLevel::Reduced);
    assert_eq!(first.effects.brightness, 70);
    assert_eq!(first.nav_on_record, NavOnRecord::Fold);
    first.save().unwrap();
    let bytes1 = std::fs::read(dir.join("preferences.json")).unwrap();
    let second = Preferences::load();
    second.save().unwrap();
    let bytes2 = std::fs::read(dir.join("preferences.json")).unwrap();
    assert_eq!(bytes1, bytes2);
    assert_eq!(second.motion, MotionLevel::Reduced);
    assert_eq!(second.nav_on_record, NavOnRecord::Fold);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_and_font_round_trip_and_invalid_values_fall_back() {
    let _env = crate::core::export::env_lock();
    let saved = Preferences {
        theme: 4,
        font: 5,
        ..Default::default()
    };
    let back: Preferences = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert_eq!((back.theme, back.font), (4, 5));
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-theme-font-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"schema_version":2,"theme":99,"font":99}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    assert_eq!((p.theme, p.font), (crate::core::theme::DEFAULT_THEME, 0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn default_photo_name_uses_template_and_dedupes() {
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-name-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences {
        directories: [dir.clone(), dir.clone()],
        prefix: "ảnh".into(),
        ..Default::default()
    };
    let first = p.path(Mode::Photo, 1);
    let name = first.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("ảnh-"), "{name}");
    assert!(name.ends_with("-1.png"), "{name}");
    std::fs::write(&first, b"x").unwrap();
    let second = p.path(Mode::Photo, 1);
    assert_ne!(first, second);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn allow_self_capture_defaults_off_and_round_trips() {
    let p: Preferences = serde_json::from_str(r#"{"prefix":"abc"}"#).unwrap();
    assert!(!p.allow_self_capture);
    let saved = Preferences {
        allow_self_capture: true,
        ..Default::default()
    };
    let back: Preferences = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert!(back.allow_self_capture);
}

#[test]
fn fresh_default_opens_shortcut_setup_once() {
    assert!(!Preferences::default().shortcuts_tour_done);
    let _env = crate::core::export::env_lock();
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-tour-migrate-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("preferences.json"),
        br#"{"prefix":"abc","keys":["Ctrl+Shift+S","Ctrl+Shift+R","Ctrl+Shift+P","Ctrl+Shift+Space"]}"#,
    )
    .unwrap();
    let _cfg = crate::core::export::set_config_dir(&dir);
    assert!(Preferences::load().shortcuts_tour_done);
    let _ = std::fs::remove_dir_all(&dir);
}

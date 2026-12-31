use super::*;

pub(super) fn migrate_loaded(mut v: Preferences, raw_json: &serde_json::Value) -> Preferences {
    let old = raw_json
        .get("schema_version")
        .and_then(|x| x.as_u64())
        .is_none_or(|n| n < SCHEMA_VERSION as u64);
    if raw_json.get("effects").is_none() {
        v.effects.region_flash = false;
        if old {
            v.effects.brightness = 70;
        }
    }
    if old {
        if let Some(old_motion) = raw_json.get("reduce_motion").and_then(|x| x.as_bool()) {
            v.motion = if old_motion {
                MotionLevel::Reduced
            } else {
                MotionLevel::System
            };
        }
        if raw_json
            .get("effects")
            .and_then(|e| e.get("brightness"))
            .and_then(|b| b.as_u64())
            == Some(25)
        {
            v.effects.brightness = 70;
        }
        if let Some(minimal) = raw_json
            .get("video")
            .and_then(|v| v.get("minimal"))
            .and_then(|m| m.as_bool())
        {
            if minimal {
                v.nav_on_record = NavOnRecord::Fold;
            }
        }
        if raw_json.get("name_template").is_none() {
            v.name_template = "{prefix}-{session}-{index}.{ext}".into();
        }
        if raw_json.get("nav_level").is_none() {
            v.nav_level = NavLevel::Full;
        }
        if raw_json.get("on_close").is_none() {
            v.on_close = CloseAction::Hide;
        }
    }
    if raw_json.get("icon_visibility").is_none() {
        v.icon_visibility = IconVisibility::Tray;
    }
    v.effects.volume = v.effects.volume.min(100);
    v.effects.brightness = v.effects.brightness.min(100);
    if let Some(b) = raw_json.get("remember").and_then(|x| x.as_bool()) {
        if raw_json.get("remember_position").is_none() {
            v.remember_position = b;
        }
        if raw_json.get("remember_area").is_none() {
            v.remember_area = b;
        }
    }
    if raw_json.get("export").is_none() {
        v.export = crate::core::export::ExportConfig::default();
        v.export.draft = crate::settings::export::migrate::legacy(&v.video, &v.prefix);
    }
    if raw_json.get("shortcuts").is_none() {
        v.shortcuts = crate::core::shortcuts::from_legacy(&v.keys, &v.enabled);
    } else if v.shortcuts.version > crate::core::shortcuts::VERSION {
        crate::logging::event(
            "SHORTCUT",
            &format!("unknown version {}", v.shortcuts.version),
        );
        v.shortcuts = Default::default();
    }
    v.shortcuts.normalize();
    if raw_json.get("shortcuts_tour_done").is_none()
        && (raw_json.get("shortcuts").is_some() || raw_json.get("keys").is_some())
    {
        v.shortcuts_tour_done = true;
    }
    let (keys, enabled) = v.shortcuts.legacy();
    v.keys = keys;
    v.enabled = enabled;
    v.export.version = crate::core::export::VERSION;
    if !(1..=240).contains(&v.video.fps) {
        v.video.fps = 30
    }
    if !matches!(v.format.as_str(), "png" | "jpg" | "webp") {
        v.format = "png".into()
    }
    v.video.bitrate_kbps = v.video.bitrate_kbps.clamp(1000, 50000);
    v.seconds = v.seconds.clamp(3, 10);
    if !matches!(v.seconds, 3 | 5 | 8 | 10) {
        let nearest = [3u8, 5, 8, 10]
            .into_iter()
            .min_by_key(|s| (*s as i32 - v.seconds as i32).abs())
            .unwrap_or(5);
        v.seconds = nearest;
    }
    v.quality = v.quality.min(100);
    v.nav_opacity = v.nav_opacity.clamp(30, 100);
    v.nav_wait = v.nav_wait.clamp(0, 30);
    migrate_settings_page(&mut v);
    normalize_theme_font(&mut v);
    v.schema_version = SCHEMA_VERSION;
    v
}

fn normalize_theme_font(v: &mut Preferences) {
    if v.theme >= crate::core::theme::THEME_COUNT {
        v.theme = crate::core::theme::DEFAULT_THEME;
    }
    if v.font >= crate::core::theme::FONT_COUNT {
        v.font = 0;
    }
}

pub(super) fn migrate_files_from(legacy: &std::path::Path, current: &std::path::Path) {
    if legacy == current || current.join("preferences.json").is_file() {
        return;
    }
    for name in [
        "preferences.json",
        "preferences.json.bak",
        "history.json",
        "sessions.json",
    ] {
        let source = legacy.join(name);
        let target = current.join(name);
        if source.is_file() && !target.exists() {
            let _ = std::fs::copy(&source, &target);
        }
    }
}

pub(super) fn migrate_portable_config() {
    if std::env::var_os("RUST_SHOT_CONFIG").is_some() {
        return;
    }
    let Some(base) = directories::BaseDirs::new() else {
        return;
    };
    let legacy = base.config_dir().join("rust-shot");
    let Ok(current) = super::config() else {
        return;
    };
    migrate_files_from(&legacy, &current);
}

pub const fn remap_legacy_settings_page(page: usize) -> usize {
    match page {
        5 => 6,
        0..=6 => page,
        _ => 0,
    }
}

fn migrate_settings_page(v: &mut Preferences) {
    if v.settings_layout < 2 {
        v.settings_page = super::remap_legacy_settings_page(v.settings_page);
        v.settings_layout = 2;
    }
    if v.settings_page >= 7 {
        v.settings_page = 0;
    }
}

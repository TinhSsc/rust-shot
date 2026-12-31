use super::*;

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

include!("migrate_migrate_loaded_1.rsinc");

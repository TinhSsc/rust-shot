fn scan(dir: &std::path::Path, bad: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            scan(&path, bad);
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy();
        if name == "theme.rs" || name.contains("tests") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap().to_ascii_lowercase();
        for needle in [
            "color32::from_rgb(",
            "color32::from_rgba",
            "color32::from_hex",
            "color32::white",
            "color32::black",
            "color32::gray",
            "color32::red",
            "color32::green",
            "color32::blue",
            "color32::yellow",
            "0xff",
        ] {
            if src.contains(needle) {
                bad.push(format!("{}: {}", path.display(), needle));
            }
        }
    }
}

#[test]
fn themes_and_fonts_are_distinct_and_fall_back() {
    use super::*;
    let light = palette_for(0, false);
    let dark = palette_for(0, true);
    assert_eq!(palette_for(1, true).surface, light.surface);
    assert_eq!(palette_for(2, false).surface, dark.surface);
    assert_eq!(palette_for(3, false).surface, palette_for(3, true).surface);
    assert_ne!(palette_for(3, false).surface, dark.surface);
    assert_ne!(palette_for(4, true).surface, light.surface);
    assert_ne!(palette_for(5, false).surface, dark.surface);
    assert_ne!(palette_for(6, false).surface, dark.surface);
    assert_eq!(palette_for(99, false).surface, light.surface);
    assert_eq!(theme_label(1, true), "Sáng");
    assert_eq!(theme_label(3, false), "Midnight");
    assert_ne!(palette_for(7, false).surface, palette_for(7, true).surface);
    assert_eq!(palette_for(8, false).surface, palette_for(8, true).surface);
    assert_ne!(palette_for(8, false).surface, palette_for(3, true).surface);
    assert_ne!(palette_for(9, false).surface, light.surface);
    assert_ne!(palette_for(10, false).surface, light.surface);
    assert_eq!(theme_label(7, false), "Ember");
    assert_eq!(theme_label(8, true), "Đại dương");
    assert_eq!(theme_label(9, false), "Mono");
    assert_eq!(theme_label(10, false), "Blush");
    assert_eq!(theme_label(0, true), "Theo Windows");
    assert_eq!(font_label(1), "Arial");
    assert_eq!(font_label(5), "Georgia");
    assert_eq!(font_label(99), "Segoe UI");
}

#[test]
fn repeated_theme_apply_keeps_active_palette_and_switches_on_change() {
    use super::*;
    let ctx = eframe::egui::Context::default();
    apply_theme(&ctx, 2);
    assert_eq!(
        ctx.data(|d| d.get_temp::<u8>(Id::new(ACTIVE_THEME))),
        Some(2)
    );
    assert_eq!(
        ctx.data(|d| d.get_temp::<u8>(Id::new(APPLIED_THEME))),
        Some(2)
    );
    apply_theme(&ctx, 2);
    assert_eq!(active(&ctx).surface, palette_for(2, false).surface);
    apply_theme(&ctx, 1);
    assert_eq!(
        ctx.data(|d| d.get_temp::<u8>(Id::new(APPLIED_THEME))),
        Some(1)
    );
    let _ = palette_for(1, false);
}

#[test]
fn colours_live_only_in_theme() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut bad = Vec::new();
    scan(&root, &mut bad);
    assert!(
        bad.is_empty(),
        "hardcoded colours outside theme.rs: {bad:?}"
    );
}

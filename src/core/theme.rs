use eframe::egui::*;

pub const BAR_H: f32 = 48.;
pub const BAR_RADIUS: f32 = 24.;
pub const MENU_ICON: f32 = 16.;
pub const PANEL_RADIUS: f32 = 14.;

#[allow(dead_code)]
pub mod timing {
    pub const BUTTON_MS: u64 = 100;
    pub const MENU_MS: u64 = 120;
    pub const PANEL_MS: u64 = 180;
    pub const TOOLTIP_MS: u64 = 600;
    pub const SPINNER_MS: u64 = 200;
    pub const PROGRESS_MS: u64 = 1000;
    pub const DETAIL_MS: u64 = 5000;
}

pub struct Palette {
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub muted_panel: Color32,
    pub well: Color32,
    pub blue: Color32,
    pub edge: Color32,
    pub divider: Color32,
    pub tab_active: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub pause: Color32,
    pub on_danger: Color32,
    pub stop_bg: Color32,
    pub focus: Color32,
    pub shadow: Color32,
    pub toggle_knob: Color32,
    pub on_accent: Color32,
}
pub fn palette(dark: bool) -> Palette {
    let c = Color32::from_rgb;
    if dark {
        Palette {
            surface: c(38, 49, 64),
            text: c(241, 245, 251),
            muted: c(151, 164, 180),
            muted_panel: c(151, 164, 180),
            well: c(57, 71, 88),
            blue: c(128, 182, 255),
            edge: c(57, 71, 88),
            divider: c(57, 71, 88),
            tab_active: c(26, 64, 107),
            danger: c(255, 99, 108),
            warning: c(255, 196, 104),
            pause: c(233, 152, 32),
            on_danger: c(16, 29, 48),
            stop_bg: c(80, 43, 55),
            focus: c(47, 133, 255),
            shadow: c(15, 21, 29),
            toggle_knob: c(38, 49, 64),
            on_accent: c(16, 29, 48),
        }
    } else {
        Palette {
            surface: c(255, 255, 255),
            text: c(36, 52, 72),
            muted: c(132, 146, 166),
            muted_panel: c(80, 99, 121),
            well: c(223, 230, 239),
            blue: c(19, 95, 213),
            edge: c(223, 230, 239),
            divider: c(223, 230, 239),
            tab_active: c(228, 239, 255),
            danger: c(213, 43, 64),
            warning: c(185, 106, 0),
            pause: c(233, 152, 32),
            on_danger: c(255, 255, 255),
            stop_bg: c(255, 230, 233),
            focus: c(47, 133, 255),
            shadow: c(207, 217, 230),
            toggle_knob: c(255, 255, 255),
            on_accent: c(255, 255, 255),
        }
    }
}
pub fn panels(ui: &Ui) -> Palette {
    let mut p = palette(ui.visuals().dark_mode);
    p.muted = p.muted_panel;
    p
}

pub fn custom_rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
pub fn image_tint(alpha: u8) -> Color32 {
    Color32::from_white_alpha(alpha)
}
pub fn ghost_tint() -> Color32 {
    Color32::from_white_alpha(92)
}
pub fn checker(dark: bool) -> (Color32, Color32) {
    if dark {
        (Color32::from_gray(58), Color32::from_gray(44))
    } else {
        (Color32::from_gray(214), Color32::from_gray(232))
    }
}
pub fn platform_brand(name: &str) -> Color32 {
    let c = Color32::from_rgb;
    match name {
        "YouTube" => c(239, 22, 30),
        "TikTok" => c(16, 18, 24),
        "Instagram" => c(225, 48, 108),
        "Facebook" => c(24, 119, 242),
        "LinkedIn" => c(10, 102, 194),
        "X" => c(18, 18, 18),
        "Vimeo" => c(26, 183, 234),
        "Twitch" => c(145, 70, 255),
        _ => c(65, 105, 149),
    }
}
pub fn mix_rgb(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0., 1.);
    let ch = |x: u8, y: u8| (x as f32 * (1. - t) + y as f32 * t).round().clamp(0., 255.) as u8;
    Color32::from_rgba_unmultiplied(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()), 255)
}
pub fn grid_line() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, 168)
}
pub fn safe_line() -> Color32 {
    Color32::from_rgb(255, 220, 125)
}
pub fn safe_dim() -> Color32 {
    Color32::from_rgba_unmultiplied(8, 21, 43, 102)
}
pub fn handle_fill() -> Color32 {
    Color32::from_rgb(255, 255, 255)
}
pub fn video_trace() -> Color32 {
    Color32::from_rgba_unmultiplied(153, 213, 255, 210)
}

pub fn preview_stage() -> Color32 {
    Color32::from_rgb(20, 34, 54)
}
pub const IMAGE_TINT: Color32 = Color32::WHITE;
pub mod native {
    pub const PILL: u32 = 0xff2f_2118;
    pub const PILL_TEXT: u32 = 0xffffff;
    pub const REC: u32 = 0xffef4444;
    pub const PAUSE: u32 = 0xfff5b820;
    pub const SAVED: u32 = 0xff22b573;
    pub fn white(alpha: u8) -> u32 {
        u32::from_ne_bytes([alpha; 4])
    }
    pub const MASK_DIM: u32 = 38 << 24;
    pub const MASK_CLEAR: u32 = 1 << 24;
    pub const MASK_EDGE: u32 = 0xffff_ffff;
    pub const MASK_KEYLINE: u32 = 0x8500_0000;
    pub const MASK_HANDLE: u32 = 0xff2563eb;
}

pub fn style_panel(ui: &mut Ui, reduce: bool) {
    let p = panels(ui);
    let style = ui.style_mut();
    style.animation_time = if reduce { 0. } else { 0.10 };
    let v = &mut style.visuals;
    v.selection.bg_fill = p.tab_active;
    v.selection.stroke.color = p.blue;
    v.override_text_color = Some(p.text);
    v.error_fg_color = p.danger;
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.well;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1_f32, p.edge);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, p.divider);
    v.widgets.noninteractive.fg_stroke.color = p.text;
    for (w, fill, border) in [
        (&mut v.widgets.inactive, p.well, p.edge),
        (&mut v.widgets.hovered, p.tab_active, p.blue),
        (&mut v.widgets.active, p.tab_active, p.blue),
        (&mut v.widgets.open, p.tab_active, p.blue),
    ] {
        w.weak_bg_fill = fill;
        w.bg_fill = fill;
        w.bg_stroke = Stroke::new(1_f32, border);
        w.fg_stroke.color = p.text;
        w.corner_radius = CornerRadius::same(8);
        w.expansion = 0.;
    }
    style.spacing.item_spacing = vec2(8., 6.);
    style.spacing.interact_size.y = 28.;
    style.spacing.button_padding = vec2(10., 5.);
    style.spacing.scroll.bar_width = 6.;
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style.text_styles.insert(TextStyle::Button, strong(13.));
    style.text_styles.insert(TextStyle::Heading, strong(17.));
}
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Strong".into()))
}
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var("WINDIR")
        .ok()
        .map(|r| std::path::Path::new(&r).join("Fonts"));
    if let Some(dir) = &dir {
        if let Ok(bytes) = std::fs::read(dir.join("segoeui.ttf")) {
            fonts
                .font_data
                .insert("Segoe".into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .insert(0, "Segoe".into());
        }
    }
    let mut strong = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(dir) = &dir {
        if let Ok(bytes) = std::fs::read(dir.join("seguisb.ttf")) {
            fonts
                .font_data
                .insert("SegoeSemibold".into(), FontData::from_owned(bytes).into());
            strong.insert(0, "SegoeSemibold".into());
        }
    }
    fonts
        .families
        .insert(FontFamily::Name("Strong".into()), strong);
    ctx.set_fonts(fonts);
    ctx.set_theme(ThemePreference::Light);
}

#[cfg(test)]
mod tests {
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
    fn colours_live_only_in_theme() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut bad = Vec::new();
        scan(&root, &mut bad);
        assert!(
            bad.is_empty(),
            "hardcoded colours outside theme.rs: {bad:?}"
        );
    }
}

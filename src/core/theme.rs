use eframe::egui::*;
mod fonts;
mod options;
mod style;
pub use fonts::apply_font;
pub use options::{font_label, theme_is_dark, theme_label, FONT_COUNT, THEME_COUNT};
pub use style::{strong, style_panel};

pub const BAR_H: f32 = 48.;
pub const BAR_RADIUS: f32 = 24.;
pub const MENU_ICON: f32 = 16.;
pub const PANEL_RADIUS: f32 = 14.;
const MOCHA_ID: u8 = 11;
pub const DEFAULT_THEME: u8 = MOCHA_ID;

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
const ACTIVE_THEME: &str = "active-theme";
const APPLIED_THEME: &str = "applied-theme";

pub fn palette_for(theme: u8, system_dark: bool) -> Palette {
    let c = Color32::from_rgb;
    match theme {
        MOCHA_ID => {
            let m = catppuccin_egui::MOCHA;
            Palette {
                surface: m.base,
                text: m.text,
                muted: m.subtext0,
                muted_panel: m.subtext1,
                well: m.surface0,
                blue: m.blue,
                edge: m.surface2,
                divider: m.surface1,
                tab_active: m.surface1,
                danger: m.red,
                warning: m.peach,
                pause: m.yellow,
                on_danger: m.crust,
                stop_bg: m.mantle,
                focus: m.lavender,
                shadow: m.crust,
                toggle_knob: m.text,
                on_accent: m.crust,
            }
        }
        3 => Palette {
            surface: c(24, 32, 48),
            text: c(232, 239, 251),
            muted: c(140, 155, 178),
            muted_panel: c(140, 155, 178),
            well: c(37, 48, 68),
            blue: c(125, 183, 255),
            edge: c(37, 48, 68),
            divider: c(37, 48, 68),
            tab_active: c(28, 62, 105),
            danger: c(255, 107, 122),
            warning: c(245, 194, 107),
            pause: c(233, 152, 32),
            on_danger: c(12, 20, 34),
            stop_bg: c(76, 40, 54),
            focus: c(76, 154, 255),
            shadow: c(8, 12, 20),
            toggle_knob: c(24, 32, 48),
            on_accent: c(12, 20, 34),
        },
        4 => Palette {
            surface: c(251, 244, 230),
            text: c(62, 47, 28),
            muted: c(138, 118, 90),
            muted_panel: c(110, 90, 62),
            well: c(239, 227, 205),
            blue: c(162, 84, 27),
            edge: c(228, 213, 185),
            divider: c(228, 213, 185),
            tab_active: c(243, 223, 192),
            danger: c(179, 38, 30),
            warning: c(154, 91, 0),
            pause: c(199, 122, 18),
            on_danger: c(255, 255, 255),
            stop_bg: c(249, 218, 213),
            focus: c(167, 85, 16),
            shadow: c(216, 199, 170),
            toggle_knob: c(255, 255, 255),
            on_accent: c(255, 255, 255),
        },
        5 => Palette {
            surface: c(24, 40, 32),
            text: c(234, 245, 237),
            muted: c(157, 179, 164),
            muted_panel: c(157, 179, 164),
            well: c(35, 56, 45),
            blue: c(123, 216, 160),
            edge: c(35, 56, 45),
            divider: c(35, 56, 45),
            tab_active: c(31, 74, 54),
            danger: c(255, 122, 122),
            warning: c(242, 193, 78),
            pause: c(233, 162, 59),
            on_danger: c(12, 28, 20),
            stop_bg: c(74, 46, 51),
            focus: c(92, 203, 142),
            shadow: c(9, 18, 13),
            toggle_knob: c(24, 40, 32),
            on_accent: c(12, 28, 20),
        },
        6 => Palette {
            surface: c(0, 0, 0),
            text: c(255, 255, 255),
            muted: c(200, 200, 200),
            muted_panel: c(230, 230, 230),
            well: c(26, 26, 26),
            blue: c(255, 212, 0),
            edge: c(255, 255, 255),
            divider: c(160, 160, 160),
            tab_active: c(51, 44, 0),
            danger: c(255, 77, 77),
            warning: c(255, 225, 77),
            pause: c(255, 196, 0),
            on_danger: c(0, 0, 0),
            stop_bg: c(77, 0, 0),
            focus: c(0, 229, 255),
            shadow: c(0, 0, 0),
            toggle_knob: c(0, 0, 0),
            on_accent: c(0, 0, 0),
        },
        7 => {
            if system_dark {
                Palette {
                    surface: c(42, 30, 25),
                    text: c(251, 239, 232),
                    muted: c(192, 167, 154),
                    muted_panel: c(192, 167, 154),
                    well: c(58, 42, 35),
                    blue: c(255, 147, 100),
                    edge: c(58, 42, 35),
                    divider: c(58, 42, 35),
                    tab_active: c(74, 42, 28),
                    danger: c(255, 122, 122),
                    warning: c(255, 196, 104),
                    pause: c(240, 160, 58),
                    on_danger: c(42, 18, 15),
                    stop_bg: c(74, 35, 38),
                    focus: c(255, 147, 100),
                    shadow: c(20, 13, 10),
                    toggle_knob: c(42, 30, 25),
                    on_accent: c(42, 18, 15),
                }
            } else {
                Palette {
                    surface: c(255, 250, 246),
                    text: c(43, 27, 20),
                    muted: c(124, 103, 92),
                    muted_panel: c(107, 83, 70),
                    well: c(246, 231, 222),
                    blue: c(184, 58, 15),
                    edge: c(239, 220, 209),
                    divider: c(239, 220, 209),
                    tab_active: c(251, 224, 210),
                    danger: c(192, 39, 58),
                    warning: c(154, 91, 0),
                    pause: c(199, 122, 18),
                    on_danger: c(255, 255, 255),
                    stop_bg: c(249, 218, 214),
                    focus: c(228, 87, 46),
                    shadow: c(230, 210, 198),
                    toggle_knob: c(255, 255, 255),
                    on_accent: c(255, 255, 255),
                }
            }
        }
        8 => Palette {
            surface: c(18, 48, 51),
            text: c(230, 245, 242),
            muted: c(147, 184, 179),
            muted_panel: c(147, 184, 179),
            well: c(27, 65, 68),
            blue: c(79, 209, 197),
            edge: c(27, 65, 68),
            divider: c(27, 65, 68),
            tab_active: c(31, 82, 84),
            danger: c(255, 123, 123),
            warning: c(245, 196, 107),
            pause: c(233, 162, 59),
            on_danger: c(6, 32, 31),
            stop_bg: c(63, 42, 51),
            focus: c(79, 209, 197),
            shadow: c(7, 22, 23),
            toggle_knob: c(18, 48, 51),
            on_accent: c(6, 32, 31),
        },
        9 => Palette {
            surface: c(250, 250, 251),
            text: c(22, 24, 28),
            muted: c(110, 115, 123),
            muted_panel: c(74, 78, 85),
            well: c(236, 238, 241),
            blue: c(47, 52, 59),
            edge: c(225, 228, 232),
            divider: c(225, 228, 232),
            tab_active: c(230, 232, 235),
            danger: c(193, 38, 58),
            warning: c(138, 90, 0),
            pause: c(181, 115, 20),
            on_danger: c(255, 255, 255),
            stop_bg: c(243, 221, 224),
            focus: c(75, 85, 99),
            shadow: c(214, 217, 222),
            toggle_knob: c(255, 255, 255),
            on_accent: c(255, 255, 255),
        },
        10 => Palette {
            surface: c(255, 247, 248),
            text: c(58, 31, 39),
            muted: c(132, 96, 108),
            muted_panel: c(124, 85, 96),
            well: c(248, 227, 232),
            blue: c(194, 58, 99),
            edge: c(240, 214, 221),
            divider: c(240, 214, 221),
            tab_active: c(249, 220, 228),
            danger: c(179, 27, 53),
            warning: c(154, 91, 0),
            pause: c(199, 122, 18),
            on_danger: c(255, 255, 255),
            stop_bg: c(248, 215, 220),
            focus: c(217, 79, 116),
            shadow: c(232, 207, 214),
            toggle_knob: c(255, 255, 255),
            on_accent: c(255, 255, 255),
        },
        _ => palette(theme_is_dark(theme, system_dark)),
    }
}

pub fn active(ctx: &Context) -> Palette {
    let theme = ctx
        .data(|d| d.get_temp::<u8>(Id::new(ACTIVE_THEME)))
        .unwrap_or(0);
    palette_for(theme, ctx.style().visuals.dark_mode)
}

// All dark themes share one egui style. Preserve the original for saved preferences.
type DarkStyles = [std::sync::Arc<Style>; 2];

pub fn install_mocha(ctx: &Context, original: std::sync::Arc<Style>) {
    ctx.style_mut(|s| {
        // Match the existing panel metrics.
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(10., 5.);
        s.visuals.window_corner_radius = CornerRadius::same(PANEL_RADIUS as u8);
        let w = &mut s.visuals.widgets;
        for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            state.corner_radius = CornerRadius::same(8);
        }
    });
    let styles: DarkStyles = [original, ctx.style()];
    ctx.data_mut(|d| d.insert_temp(Id::new("dark_styles"), styles));
}

pub fn apply_theme(ctx: &Context, theme: u8) {
    let theme = if theme < THEME_COUNT {
        theme
    } else {
        DEFAULT_THEME
    };
    if ctx.data(|d| d.get_temp::<u8>(Id::new(APPLIED_THEME))) == Some(theme) {
        return;
    }
    ctx.data_mut(|d| {
        d.insert_temp(Id::new(ACTIVE_THEME), theme);
        d.insert_temp(Id::new(APPLIED_THEME), theme);
    });
    if let Some(styles) = ctx.data(|d| d.get_temp::<DarkStyles>(Id::new("dark_styles"))) {
        let source = &styles[usize::from(theme == MOCHA_ID)];
        ctx.style_mut_of(Theme::Dark, |s| {
            s.visuals = source.visuals.clone();
            s.spacing = source.spacing.clone();
        });
    }
    ctx.set_theme(match theme {
        1 | 4 | 9 | 10 => ThemePreference::Light,
        2 | 3 | 5 | 6 | 8 | MOCHA_ID => ThemePreference::Dark,
        _ => ThemePreference::System,
    });
}

pub fn panels(ui: &Ui) -> Palette {
    let mut p = active(ui.ctx());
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

pub fn install(ctx: &Context) {
    fonts::install(ctx);
    ctx.data_mut(|d| d.insert_temp(Id::new(ACTIVE_THEME), 0u8));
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
    fn default_theme_light_system_uses_dark_mocha() {
        use super::*;
        let ctx = Context::default();
        apply_theme(&ctx, DEFAULT_THEME);
        assert!(ctx.style().visuals.dark_mode);
        assert!(theme_is_dark(DEFAULT_THEME, false));
        assert_eq!(active(&ctx).surface, catppuccin_egui::MOCHA.base);
        assert_eq!(theme_label(DEFAULT_THEME, true), "Catppuccin Mocha");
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

use eframe::egui::*;
mod fonts;
mod options;
mod style;
pub use fonts::apply_font;
pub use options::{font_label, theme_is_dark, theme_label, FONT_COUNT, THEME_COUNT};
pub use style::{slider, strong, style_panel};

pub const BAR_H: f32 = 48.;
pub const BAR_RADIUS: f32 = 24.;
pub const TASKBAR_RADIUS: f32 = 10.;
pub const MENU_ICON: f32 = 16.;
pub const PANEL_RADIUS: f32 = 14.;
pub const CONTROL_RADIUS: u8 = 14;
pub const PILL_RADIUS: u8 = 17;
pub const BUTTON_RADIUS: u8 = 16;
pub const ACTION_RADIUS: u8 = 18;
pub const ROW_RADIUS: u8 = 10;
pub const STATUS_ICON: f32 = 18.;
pub const DEFAULT_THEME: u8 = 7;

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
    pub action: Color32,
    pub on_action: Color32,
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
            surface: c(30, 32, 38),
            text: c(239, 241, 247),
            muted: c(169, 177, 195),
            muted_panel: c(176, 184, 201),
            well: c(43, 46, 55),
            blue: c(146, 190, 255),
            edge: c(65, 69, 81),
            divider: c(51, 54, 64),
            tab_active: c(40, 59, 88),
            danger: c(255, 99, 108),
            action: c(255, 99, 108),
            warning: c(255, 196, 104),
            pause: c(233, 152, 32),
            on_danger: c(16, 29, 48),
            on_action: c(16, 29, 48),
            stop_bg: c(80, 43, 55),
            focus: c(47, 133, 255),
            shadow: c(15, 21, 29),
            toggle_knob: c(24, 29, 40),
            on_accent: c(16, 29, 48),
        }
    } else {
        Palette {
            surface: c(253, 253, 255),
            text: c(31, 36, 48),
            muted: c(96, 106, 125),
            muted_panel: c(84, 94, 114),
            well: c(240, 242, 247),
            blue: c(30, 86, 192),
            edge: c(210, 215, 226),
            divider: c(229, 232, 240),
            tab_active: c(227, 237, 255),
            danger: c(213, 43, 64),
            action: c(213, 43, 64),
            warning: c(185, 106, 0),
            pause: c(166, 98, 0),
            on_danger: c(255, 255, 255),
            on_action: c(255, 255, 255),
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

fn midnight() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(255, 107, 122),
        warning: c(245, 194, 107),
        pause: c(233, 152, 32),
        on_danger: c(12, 20, 34),
        on_action: c(12, 20, 34),
        stop_bg: c(76, 40, 54),
        focus: c(76, 154, 255),
        shadow: c(8, 12, 20),
        toggle_knob: c(24, 32, 48),
        on_accent: c(12, 20, 34),
    }
}

fn sepia() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(179, 38, 30),
        warning: c(154, 91, 0),
        pause: c(199, 122, 18),
        on_danger: c(255, 255, 255),
        on_action: c(255, 255, 255),
        stop_bg: c(249, 218, 213),
        focus: c(167, 85, 16),
        shadow: c(216, 199, 170),
        toggle_knob: c(255, 255, 255),
        on_accent: c(255, 255, 255),
    }
}

fn forest() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(255, 122, 122),
        warning: c(242, 193, 78),
        pause: c(233, 162, 59),
        on_danger: c(12, 28, 20),
        on_action: c(12, 28, 20),
        stop_bg: c(74, 46, 51),
        focus: c(92, 203, 142),
        shadow: c(9, 18, 13),
        toggle_knob: c(24, 40, 32),
        on_accent: c(12, 28, 20),
    }
}

fn high_contrast() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(255, 77, 77),
        warning: c(255, 225, 77),
        pause: c(255, 196, 0),
        on_danger: c(0, 0, 0),
        on_action: c(0, 0, 0),
        stop_bg: c(77, 0, 0),
        focus: c(0, 229, 255),
        shadow: c(0, 0, 0),
        toggle_knob: c(0, 0, 0),
        on_accent: c(0, 0, 0),
    }
}

fn ocean() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(255, 123, 123),
        warning: c(245, 196, 107),
        pause: c(233, 162, 59),
        on_danger: c(6, 32, 31),
        on_action: c(6, 32, 31),
        stop_bg: c(63, 42, 51),
        focus: c(79, 209, 197),
        shadow: c(7, 22, 23),
        toggle_knob: c(18, 48, 51),
        on_accent: c(6, 32, 31),
    }
}

fn mono() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(193, 38, 58),
        warning: c(138, 90, 0),
        pause: c(181, 115, 20),
        on_danger: c(255, 255, 255),
        on_action: c(255, 255, 255),
        stop_bg: c(243, 221, 224),
        focus: c(75, 85, 99),
        shadow: c(214, 217, 222),
        toggle_knob: c(255, 255, 255),
        on_accent: c(255, 255, 255),
    }
}

fn rose() -> Palette {
    let c = Color32::from_rgb;
    Palette {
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
        action: c(179, 27, 53),
        warning: c(154, 91, 0),
        pause: c(199, 122, 18),
        on_danger: c(255, 255, 255),
        on_action: c(255, 255, 255),
        stop_bg: c(248, 215, 220),
        focus: c(217, 79, 116),
        shadow: c(232, 207, 214),
        toggle_knob: c(255, 255, 255),
        on_accent: c(255, 255, 255),
    }
}

#[cfg(test)]
mod tests;
include!("theme.rsinc");

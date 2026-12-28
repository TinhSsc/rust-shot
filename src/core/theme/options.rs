pub const THEME_COUNT: u8 = 12;
pub const FONT_COUNT: u8 = 6;

pub fn theme_label(theme: u8, vi: bool) -> &'static str {
    crate::i18n::labels::theme(theme, crate::i18n::Language::from_vi(vi))
}

pub fn theme_is_dark(theme: u8, system_dark: bool) -> bool {
    match theme {
        1 | 4 | 9 | 10 => false,
        2 | 3 | 5 | 6 | 8 | 11 => true,
        _ => system_dark,
    }
}

pub fn font_label(font: u8) -> &'static str {
    match font {
        1 => "Arial",
        2 => "Tahoma",
        3 => "Verdana",
        4 => "Calibri",
        5 => "Georgia",
        _ => "Segoe UI",
    }
}

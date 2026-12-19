pub const THEME_COUNT: u8 = 7;
pub const FONT_COUNT: u8 = 6;

pub fn theme_label(theme: u8, vi: bool) -> &'static str {
    match (theme, vi) {
        (1, true) => "Sáng",
        (1, false) => "Light",
        (2, true) => "Tối",
        (2, false) => "Dark",
        (3, true) => "Đêm xanh",
        (3, false) => "Midnight",
        (4, true) => "Giấy ấm",
        (4, false) => "Sepia",
        (5, true) => "Rừng",
        (5, false) => "Forest",
        (6, true) => "Tương phản cao",
        (6, false) => "High contrast",
        (_, true) => "Theo Windows",
        (_, false) => "Follow Windows",
    }
}

pub fn theme_is_dark(theme: u8, system_dark: bool) -> bool {
    match theme {
        1 | 4 => false,
        2 | 3 | 5 | 6 => true,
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

use super::Language;

pub fn motion_level(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("System", Language::Vi) => "Theo Windows",
        ("System", Language::En) => "Follow Windows",
        ("Full", Language::Vi) => "Đầy đủ",
        ("Full", Language::En) => "Full",
        ("Reduced", Language::Vi) => "Giảm",
        ("Reduced", Language::En) => "Reduced",
        ("Off", Language::Vi) => "Tắt",
        ("Off", Language::En) => "Off",
        (_, _) => "",
    }
}

pub fn load_issue(key: &str, arg: &str, lang: Language) -> String {
    match (key, lang) {
        ("NewerVersion", Language::Vi) => format!(
            "Tệp cấu hình thuộc phiên bản mới hơn ({arg}). Đang dùng mặc định và không ghi đè tệp này."
        ),
        ("NewerVersion", Language::En) => format!(
            "The settings file is from a newer version ({arg}). Running on defaults and keeping the file untouched."
        ),
        ("CorruptRecovered", Language::Vi) => {
            "Tệp cấu hình bị hỏng; đã dùng bản dự phòng hợp lệ gần nhất.".into()
        }
        ("CorruptRecovered", Language::En) => {
            "The settings file was corrupt; restored the last valid backup.".into()
        }
        ("CorruptReset", Language::Vi) => {
            "Tệp cấu hình bị hỏng và không có bản dự phòng; đang dùng mặc định.".into()
        }
        ("CorruptReset", Language::En) => {
            "The settings file was corrupt and no backup was available; using defaults.".into()
        }
        ("BackupRecovered", Language::Vi) => {
            "Đã khôi phục cấu hình từ bản dự phòng hợp lệ gần nhất.".into()
        }
        ("BackupRecovered", Language::En) => {
            "Settings were restored from the last valid backup.".into()
        }
        (_, _) => String::new(),
    }
}

use super::Language;

pub fn toast_assigned(lang: Language, key: &str, action: &str) -> String {
    match lang {
        Language::Vi => format!("Đã gán {key} cho {action}."),
        Language::En => format!("{key} assigned to {action}."),
    }
}

pub fn toast_cleared(lang: Language, action: &str) -> String {
    match lang {
        Language::Vi => format!("Đã xóa phím tắt của {action}."),
        Language::En => format!("Cleared the shortcut for {action}."),
    }
}

pub fn toast_disabled(lang: Language, action: &str) -> String {
    match lang {
        Language::Vi => format!("Đã tắt phím tắt của {action}."),
        Language::En => format!("Turned off the shortcut for {action}."),
    }
}

pub fn toast_moved(lang: Language, key: &str, from: &str, to: &str) -> String {
    match lang {
        Language::Vi => format!("Đã chuyển {key} từ {from} sang {to}."),
        Language::En => format!("Moved {key} from {from} to {to}."),
    }
}

pub fn toast_restored(lang: Language, action: &str) -> String {
    match lang {
        Language::Vi => format!("Đã khôi phục mặc định cho {action}."),
        Language::En => format!("Default restored for {action}."),
    }
}

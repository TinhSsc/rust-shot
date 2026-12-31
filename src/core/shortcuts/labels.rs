use super::Id;
use crate::i18n::Language;

pub fn action_name(id: Id, lang: Language) -> &'static str {
    match (id, lang) {
        (Id::Shot, Language::Vi) => "Chụp vùng",
        (Id::Shot, Language::En) => "Capture area",
        (Id::Record, Language::Vi) => "Bắt đầu quay",
        (Id::Record, Language::En) => "Start recording",
        (Id::Pause, Language::Vi) => "Tạm dừng",
        (Id::Pause, Language::En) => "Pause",
        (Id::Stop, Language::Vi) => "Dừng quay",
        (Id::Stop, Language::En) => "Stop recording",
        (Id::Show, Language::Vi) => "Mở rust-shot",
        (Id::Show, Language::En) => "Show rust-shot",
        (Id::AddSession, Language::Vi) => "Thêm phiên quay",
        (Id::AddSession, Language::En) => "Add recording session",
        (Id::ToggleShow, Language::Vi) => "Hiện/ẩn rust-shot",
        (Id::ToggleShow, Language::En) => "Show/hide rust-shot",
        (Id::Collapse, Language::Vi) => "Thu gọn thanh NAV",
        (Id::Collapse, Language::En) => "Collapse NAV bar",
        (Id::Expand, Language::Vi) => "Mở rộng thanh NAV",
        (Id::Expand, Language::En) => "Expand NAV bar",
    }
}

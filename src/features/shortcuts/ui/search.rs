use super::*;

pub fn action_name_vi(id: Id) -> &'static str {
    match id {
        Id::Shot => "Chụp vùng",
        Id::Record => "Bắt đầu quay",
        Id::Pause => "Tạm dừng",
        Id::Stop => "Dừng quay",
        Id::Show => "Mở rust-shot",
        Id::AddSession => "Thêm phiên quay",
        Id::ToggleShow => "Hiện/ẩn rust-shot",
        Id::Collapse => "Thu gọn thanh NAV",
        Id::Expand => "Mở rộng thanh NAV",
    }
}

pub fn action_name_en(id: Id) -> &'static str {
    match id {
        Id::Shot => "Capture area",
        Id::Record => "Start recording",
        Id::Pause => "Pause",
        Id::Stop => "Stop recording",
        Id::Show => "Show rust-shot",
        Id::AddSession => "Add recording session",
        Id::ToggleShow => "Show/hide rust-shot",
        Id::Collapse => "Collapse NAV bar",
        Id::Expand => "Expand NAV bar",
    }
}

pub fn action_name(a: &Ctx, id: Id) -> &'static str {
    if a.prefs.lang == Language::Vi {
        action_name_vi(id)
    } else {
        action_name_en(id)
    }
}

pub fn action_icon(id: Id) -> Icon {
    match id {
        Id::Shot => Icon::Camera,
        Id::Record => Icon::Video,
        Id::Pause => Icon::Pause,
        Id::Stop => Icon::Stop,
        Id::Show => Icon::Monitor,
        Id::AddSession => Icon::Plus,
        Id::ToggleShow => Icon::Maximize,
        Id::Collapse => Icon::ChevronLeft,
        Id::Expand => Icon::ChevronRight,
    }
}

pub(crate) fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        out.push(match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            other => other,
        });
    }
    out
}

pub(crate) fn search_text(id: Id, b: Option<Binding>) -> String {
    let mut text = String::new();
    text.push_str(action_name_vi(id));
    text.push(' ');
    text.push_str(action_name_en(id));
    if let Some(b) = b {
        text.push(' ');
        text.push_str(&b.text());
        text.push(' ');
        text.push_str(&b.canonical());
        text.push(' ');
        text.push_str(&b.canonical().replace('+', " "));
        text.push(' ');
        text.push_str(&sc::key_label(b.key));
    }
    fold(&text)
}

pub fn visible(a: &Ctx, id: Id) -> bool {
    let s = &a.prefs.shortcuts;
    let item = s.get(id);
    let conflicting = conflict::conflicting(s);
    if a.sc.filter == ScFilter::Bound && item.key.is_none() {
        return false;
    }
    if a.sc.filter == ScFilter::Unbound && item.key.is_some() {
        return false;
    }
    if a.sc.filter == ScFilter::Disabled && item.enabled {
        return false;
    }
    if a.sc.filter == ScFilter::Error && a.sc_errors[id.index()].is_none() {
        return false;
    }
    if a.sc.filter == ScFilter::Conflict && !conflicting.contains(&id) {
        return false;
    }
    if a.sc.filter == ScFilter::Changed && s.is_default(id) {
        return false;
    }
    let query = fold(a.sc.search.trim());
    query.is_empty() || search_text(id, item.binding()).contains(&query)
}

pub fn conflict_count(a: &Ctx) -> usize {
    conflict::conflicting(&a.prefs.shortcuts).len() / 2
}

pub fn registration_error(a: &Ctx, id: Id) -> Option<String> {
    use crate::platform::hotkeys::Failure;
    let vi = a.prefs.lang == Language::Vi;
    a.sc_errors[id.index()]
        .as_ref()
        .map(|failure| match failure {
            Failure::Taken(_) => {
                if vi {
                    "Không đăng ký được: tổ hợp đang bị Windows hoặc ứng dụng khác giữ.".to_owned()
                } else {
                    "Cannot register: Windows or another app holds it.".to_owned()
                }
            }
            Failure::Unsupported(_) => {
                if vi {
                    "Backend không hỗ trợ phím này.".to_owned()
                } else {
                    "The backend does not support this key.".to_owned()
                }
            }
            Failure::Other(_, message) => message.clone(),
        })
}

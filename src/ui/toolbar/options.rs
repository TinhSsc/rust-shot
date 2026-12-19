pub(crate) use super::panels::{collapsing, combo};
use super::*;

const SEARCH_ENTRIES: &[(usize, &str, &str, &str, SettingsSection, &str)] = &[
    (
        0,
        "Chung",
        "General",
        "ngôn ngữ khởi động đóng cửa sổ khi mở nhớ vị trí vùng chế độ giao diện chủ đề loại chữ chuyển động thông báo âm báo hiệu ứng",
        SettingsSection::None,
        "general.top",
    ),
    (
        0,
        "Khởi động cùng Windows",
        "Start with Windows",
        "startup khoi dong",
        SettingsSection::None,
        "general.startup",
    ),
    (
        0,
        "Khi đóng cửa sổ",
        "When closing",
        "dong cua so khay an",
        SettingsSection::None,
        "general.close",
    ),
    (
        0,
        "Giao diện",
        "Appearance",
        "giao dien chu de theme loai chu font chuyen dong thong bao am bao",
        SettingsSection::None,
        "general.appearance",
    ),
    (
        0,
        "Chủ đề",
        "Theme",
        "chu de theme mau sac sang toi dem xanh giay am rung tuong phan cao",
        SettingsSection::None,
        "general.theme",
    ),
    (
        0,
        "Loại chữ",
        "Font",
        "loai chu font chu arial tahoma verdana calibri georgia",
        SettingsSection::None,
        "general.font",
    ),
    (
        0,
        "Thông báo",
        "Notifications",
        "thong bao thoi gian hien thi gop thanh thoi gian bao hoan tat",
        SettingsSection::None,
        "general.notices",
    ),
    (
        0,
        "Âm báo",
        "Sounds",
        "am bao am luong man trap canh bao loi",
        SettingsSection::Effects,
        "general.effects",
    ),
    (
        0,
        "Chuyển động",
        "Motion",
        "chuyen dong giam chuyen dong theo windows",
        SettingsSection::None,
        "general.motion",
    ),
    (
        0,
        "Hiệu ứng và âm báo",
        "Effects and sounds",
        "hieu ung loe sang vien vung quay chi tiet chuyen dong am thanh",
        SettingsSection::Effects,
        "general.effects",
    ),
    (
        1,
        "Chụp ảnh",
        "Photo",
        "dinh dang tu luu sao chep hen gio con tro chup khi tha",
        SettingsSection::None,
        "photo.top",
    ),
    (
        1,
        "Chụp khi thả chuột",
        "Capture on release",
        "chup khi tha chuot capture on release",
        SettingsSection::PhotoAdvanced,
        "photo.release",
    ),
    (
        1,
        "Chất lượng ảnh",
        "Image quality",
        "chat luong jpg webp quality",
        SettingsSection::PhotoAdvanced,
        "photo.advanced",
    ),
    (
        1,
        "Bảo vệ clipboard",
        "Clipboard protection",
        "bao ve clipboard lich su dong bo",
        SettingsSection::PhotoAdvanced,
        "photo.clipboard",
    ),
    (
        1,
        "Bắt cạnh cửa sổ",
        "Snap to windows",
        "bat canh cua so",
        SettingsSection::PhotoAdvanced,
        "photo.snap",
    ),
    (
        2,
        "Quay video",
        "Record video",
        "quay video fps dem nguoc con tro am thanh xuat video",
        SettingsSection::None,
        "video.top",
    ),
    (
        2,
        "Âm thanh",
        "Audio",
        "am thanh mic micro tieng may chua ho tro",
        SettingsSection::None,
        "video.audio",
    ),
    (
        2,
        "Cấu hình xuất",
        "Export configuration",
        "xuat video export mp4",
        SettingsSection::None,
        "video.export",
    ),
    (
        2,
        "Chất lượng nhanh",
        "Quick quality",
        "chat luong nhanh quick quality",
        SettingsSection::None,
        "video.quality",
    ),
    (
        2,
        "Giữ nguồn sau khi xuất",
        "Keep source after export",
        "giu nguon sau khi xuat",
        SettingsSection::VideoAdvanced,
        "video.keep",
    ),
    (
        3,
        "Nơi lưu",
        "Storage",
        "thu muc mau ten tien to hau to thu muc tam",
        SettingsSection::None,
        "storage.top",
    ),
    (
        3,
        "Mẫu tên",
        "Name template",
        "mau ten prefix suffix index",
        SettingsSection::None,
        "storage.template",
    ),
    (
        4,
        "Phím tắt",
        "Shortcuts",
        "phim tat shortcut to hop",
        SettingsSection::None,
        "shortcuts.top",
    ),
    (
        5,
        "Giới thiệu",
        "About",
        "gioi thieu phien ban chay ngam thoat ung dung",
        SettingsSection::None,
        "about.top",
    ),
];

mod show;
pub(super) use show::show;
pub const PAGE_COUNT: usize = 6;

#[derive(Clone, Copy)]
pub(crate) struct SearchHit {
    pub page: usize,
    pub group: &'static str,
    pub title: &'static str,
    pub section: SettingsSection,
    pub anchor: &'static str,
}

pub(super) fn group_items(a: &State) -> Vec<(Icon, String)> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    vec![
        (Icon::Sliders, tr("Chung", "General").into()),
        (Icon::Camera, tr("Chụp ảnh", "Photo").into()),
        (Icon::Video, tr("Quay video", "Record video").into()),
        (Icon::Folder, tr("Nơi lưu", "Storage").into()),
        (Icon::Keyboard, t.keys_short.into()),
        (Icon::Info, tr("Giới thiệu", "About").into()),
    ]
}

fn group_label(page: usize, vi: bool) -> &'static str {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match page {
        0 => tr("Chung", "General"),
        1 => tr("Chụp ảnh", "Photo"),
        2 => tr("Quay video", "Record video"),
        3 => tr("Nơi lưu", "Storage"),
        4 => tr("Phím tắt", "Shortcuts"),
        _ => tr("Giới thiệu", "About"),
    }
}

pub(super) fn group_header(a: &State, group: usize) -> (&'static str, &'static str) {
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match group {
        0 => (
            tr("Cài đặt chung", "General settings"),
            tr(
                "Khởi động, đóng cửa sổ, giao diện và thông báo.",
                "Startup, closing, appearance and notifications.",
            ),
        ),
        1 => (
            tr("Chụp ảnh", "Photo"),
            tr(
                "Định dạng, tự lưu, sao chép và hẹn giờ chụp.",
                "Image format, auto-save, copy and capture delay.",
            ),
        ),
        2 => (
            tr("Quay video", "Record video"),
            tr(
                "Chất lượng, tốc độ khung hình, âm thanh và xuất video.",
                "Quality, frame rate, audio and export.",
            ),
        ),
        3 => (
            tr("Nơi lưu", "Storage"),
            tr(
                "Thư mục, mẫu tên tệp và dữ liệu tạm.",
                "Folders, file name template and temporary data.",
            ),
        ),
        4 => (
            tr("Phím tắt", "Shortcuts"),
            tr(
                "Bật/tắt và đổi phím tắt toàn cục.",
                "Enable and rebind global shortcuts.",
            ),
        ),
        _ => (
            tr("Giới thiệu", "About"),
            tr("Thông tin về ứng dụng.", "About this app."),
        ),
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
            _ => c,
        });
    }
    out
}

pub(crate) fn search_hits(query: &str, vi: bool) -> Vec<SearchHit> {
    let q = fold(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(SearchHit, bool)> = Vec::new();
    for (page, vi_label, en_label, keys, section, anchor) in SEARCH_ENTRIES {
        let name = if vi { vi_label } else { en_label };
        let folded_name = fold(name);
        let folded_keys = fold(keys);
        let hit = SearchHit {
            page: *page,
            group: group_label(*page, vi),
            title: name,
            section: *section,
            anchor,
        };
        if folded_name.starts_with(&q) || folded_keys.split_whitespace().any(|w| w.starts_with(&q))
        {
            hits.push((hit, true));
        } else if folded_name.contains(&q) || folded_keys.contains(&q) {
            hits.push((hit, false));
        }
    }
    hits.sort_by_key(|(hit, starts)| (!*starts, hit.page));
    hits.into_iter().map(|(hit, _)| hit).collect()
}

const SCROLL_ID: &str = "settings-scroll-anchor";

pub(crate) fn arm_scroll(ui: &mut Ui, jump: Option<SettingsJump>) {
    let id = Id::new(SCROLL_ID);
    match jump {
        Some(jump) => ui.data_mut(|d| d.insert_temp(id, jump)),
        None => ui.data_mut(|d| d.remove::<SettingsJump>(id)),
    }
}

fn take_scroll_target(ui: &mut Ui, anchor: &'static str) -> bool {
    let id = Id::new(SCROLL_ID);
    let matched = ui
        .data(|d| d.get_temp::<SettingsJump>(id))
        .is_some_and(|jump| jump.anchor == anchor);
    if matched {
        ui.data_mut(|d| d.remove::<SettingsJump>(id));
    }
    matched
}

pub(crate) fn scroll_target(ui: &mut Ui, anchor: &'static str, rect: Rect) {
    if take_scroll_target(ui, anchor) {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}

fn anchor_align<R>(
    ui: &mut Ui,
    anchor: &'static str,
    align: Align,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let r = ui.scope(add);
    if take_scroll_target(ui, anchor) {
        ui.scroll_to_rect(r.response.rect, Some(align));
    }
    r.inner
}

pub(crate) fn anchor<R>(ui: &mut Ui, anchor: &'static str, add: impl FnOnce(&mut Ui) -> R) -> R {
    anchor_align(ui, anchor, Align::Center, add)
}

pub(crate) fn anchor_top<R>(
    ui: &mut Ui,
    anchor: &'static str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    anchor_align(ui, anchor, Align::Min, add)
}

pub(super) fn slider<T: emath::Numeric>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    unit: &str,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Slider::new(value, range).suffix(unit));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_hits_theme_entry_carries_group_and_anchor() {
        let hits = search_hits("chủ đề", true);
        let hit = hits.iter().find(|hit| hit.title == "Chủ đề").unwrap();
        assert_eq!(hit.group, "Chung");
        assert_eq!(hit.anchor, "general.theme");
        assert_eq!(hit.section, SettingsSection::None);
    }

    #[test]
    fn search_hits_effects_entry_opens_effects_section() {
        let hits = search_hits("hieu ung", true);
        assert!(hits.iter().any(|hit| {
            hit.title == "Hiệu ứng và âm báo"
                && hit.section == SettingsSection::Effects
                && hit.anchor == "general.effects"
        }));
    }

    #[test]
    fn search_hits_photo_advanced_entry_opens_advanced_section() {
        let hits = search_hits("chat luong", true);
        assert!(hits.iter().any(|hit| {
            hit.title == "Chất lượng ảnh"
                && hit.section == SettingsSection::PhotoAdvanced
                && hit.anchor == "photo.advanced"
        }));
    }

    #[test]
    fn search_hits_video_quick_quality_returns_video_page_without_advanced() {
        let hits = search_hits("chat luong", true);
        assert!(hits.iter().any(|hit| {
            hit.title == "Chất lượng nhanh"
                && hit.group == "Quay video"
                && hit.section == SettingsSection::None
                && hit.anchor == "video.quality"
        }));
        assert!(!hits.iter().any(|hit| {
            hit.title == "Chất lượng nhanh" && hit.section == SettingsSection::VideoAdvanced
        }));
        let en = search_hits("quality", false);
        assert!(en.iter().any(|hit| {
            hit.title == "Quick quality"
                && hit.group == "Record video"
                && hit.section == SettingsSection::None
                && hit.anchor == "video.quality"
        }));
    }
}

pub(crate) use super::panels::{collapsing, combo};
use super::*;

type SearchLabel = fn(&crate::i18n::Text) -> &'static str;
type SearchEntry = (
    usize,
    SearchLabel,
    &'static str,
    SettingsSection,
    &'static str,
);
const SEARCH_ENTRIES: &[SearchEntry] = &[
    (
        0,
        |t| t.search_general,
        crate::i18n::SEARCH_KEYS_GENERAL,
        SettingsSection::None,
        "general.top",
    ),
    (
        0,
        |t| t.search_start_with_windows,
        crate::i18n::search_keys::START_WITH_WINDOWS,
        SettingsSection::None,
        "general.startup",
    ),
    (
        0,
        |t| t.search_icon_visibility,
        crate::i18n::search_keys::ICON_VISIBILITY,
        SettingsSection::None,
        "general.icons",
    ),
    (
        0,
        |t| t.search_when_closing,
        crate::i18n::search_keys::WHEN_CLOSING,
        SettingsSection::None,
        "general.close",
    ),
    (
        0,
        |t| t.search_always_on_top,
        crate::i18n::search_keys::ALWAYS_ON_TOP,
        SettingsSection::None,
        "general.topmost",
    ),
    (
        0,
        |t| t.search_self_capture,
        crate::i18n::search_keys::SELF_CAPTURE,
        SettingsSection::None,
        "general.self_capture",
    ),
    (
        0,
        |t| t.search_window_app,
        crate::i18n::search_keys::WINDOW_APP,
        SettingsSection::None,
        "general.window",
    ),
    (
        0,
        |t| t.search_appearance,
        crate::i18n::search_keys::APPEARANCE,
        SettingsSection::None,
        "general.appearance",
    ),
    (
        0,
        |t| t.search_theme,
        crate::i18n::search_keys::THEME,
        SettingsSection::None,
        "general.theme",
    ),
    (
        0,
        |t| t.search_font,
        crate::i18n::search_keys::FONT,
        SettingsSection::None,
        "general.font",
    ),
    (
        0,
        |t| t.search_notifications,
        crate::i18n::search_keys::NOTIFICATIONS,
        SettingsSection::None,
        "general.notices",
    ),
    (
        0,
        |t| t.search_sounds,
        crate::i18n::search_keys::SOUNDS,
        SettingsSection::Effects,
        "general.effects",
    ),
    (
        0,
        |t| t.search_motion,
        crate::i18n::search_keys::MOTION,
        SettingsSection::None,
        "general.motion",
    ),
    (
        0,
        |t| t.search_effects_and_sounds,
        crate::i18n::search_keys::EFFECTS_AND_SOUNDS,
        SettingsSection::Effects,
        "general.effects",
    ),
    (
        1,
        |t| t.search_photo,
        crate::i18n::search_keys::PHOTO,
        SettingsSection::None,
        "photo.top",
    ),
    (
        1,
        |t| t.search_capture_on_release,
        crate::i18n::search_keys::CAPTURE_ON_RELEASE,
        SettingsSection::PhotoAdvanced,
        "photo.release",
    ),
    (
        1,
        |t| t.search_image_quality,
        crate::i18n::search_keys::IMAGE_QUALITY,
        SettingsSection::PhotoAdvanced,
        "photo.advanced",
    ),
    (
        1,
        |t| t.search_clipboard_protection,
        crate::i18n::search_keys::CLIPBOARD_PROTECTION,
        SettingsSection::PhotoAdvanced,
        "photo.clipboard",
    ),
    (
        1,
        |t| t.search_snap_to_windows,
        crate::i18n::search_keys::SNAP_TO_WINDOWS,
        SettingsSection::PhotoAdvanced,
        "photo.snap",
    ),
    (
        2,
        |t| t.search_record_video,
        crate::i18n::search_keys::RECORD_VIDEO,
        SettingsSection::None,
        "video.top",
    ),
    (
        2,
        |t| t.search_audio,
        crate::i18n::search_keys::AUDIO,
        SettingsSection::None,
        "video.audio",
    ),
    (
        2,
        |t| t.search_export_configuration,
        crate::i18n::search_keys::EXPORT_CONFIGURATION,
        SettingsSection::None,
        "video.export",
    ),
    (
        2,
        |t| t.search_quick_quality,
        crate::i18n::search_keys::QUICK_QUALITY,
        SettingsSection::None,
        "video.quality",
    ),
    (
        2,
        |t| t.search_keep_source_after_export,
        crate::i18n::search_keys::KEEP_SOURCE_AFTER_EXPORT,
        SettingsSection::VideoAdvanced,
        "video.keep",
    ),
    (
        3,
        |t| t.search_storage,
        crate::i18n::search_keys::STORAGE,
        SettingsSection::None,
        "storage.top",
    ),
    (
        3,
        |t| t.search_name_template,
        crate::i18n::search_keys::NAME_TEMPLATE,
        SettingsSection::None,
        "storage.template",
    ),
    (
        4,
        |t| t.search_shortcuts_2,
        crate::i18n::search_keys::SHORTCUTS_2,
        SettingsSection::None,
        "shortcuts.top",
    ),
    (
        5,
        |t| t.search_about,
        crate::i18n::search_keys::ABOUT,
        SettingsSection::None,
        "about.top",
    ),
    (
        5,
        |t| t.update,
        crate::i18n::search_keys::ABOUT_UPDATE,
        SettingsSection::None,
        "about.updates",
    ),
    (
        5,
        |t| t.logs_folder,
        crate::i18n::search_keys::ABOUT_LOGS,
        SettingsSection::AboutAdvanced,
        "about.advanced",
    ),
    (
        5,
        |t| t.copy_diagnostics,
        crate::i18n::search_keys::ABOUT_DIAGNOSTICS,
        SettingsSection::AboutAdvanced,
        "about.advanced",
    ),
    (
        5,
        |t| t.technical_info,
        crate::i18n::search_keys::ABOUT_TECHNICAL,
        SettingsSection::AboutAdvanced,
        "about.advanced",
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

#[derive(Clone)]
struct GroupItemsCache {
    lang: Language,
    items: Vec<(Icon, String)>,
}

pub(super) fn group_items_cached(ui: &Ui, lang: Language) -> Vec<(Icon, String)> {
    let id = Id::new("settings-group-items");
    if let Some(c) = ui.data(|d| d.get_temp::<GroupItemsCache>(id)) {
        if c.lang == lang {
            return c.items;
        }
    }
    let t = lang.text();
    let vi = lang == Language::Vi;
    let items = vec![
        (Icon::Sliders, crate::i18n::text(vi).general.into()),
        (Icon::Camera, crate::i18n::text(vi).photo_2.into()),
        (Icon::Video, crate::i18n::text(vi).record_video.into()),
        (Icon::Folder, crate::i18n::text(vi).storage.into()),
        (Icon::Keyboard, t.keys_short.into()),
        (Icon::Info, crate::i18n::text(vi).about.into()),
    ];
    ui.data_mut(|d| {
        d.insert_temp(
            id,
            GroupItemsCache {
                lang,
                items: items.clone(),
            },
        )
    });
    items
}

fn group_label(page: usize, vi: bool) -> &'static str {
    match page {
        0 => crate::i18n::text(vi).general,
        1 => crate::i18n::text(vi).photo_2,
        2 => crate::i18n::text(vi).record_video,
        3 => crate::i18n::text(vi).storage,
        4 => crate::i18n::text(vi).shortcuts,
        _ => crate::i18n::text(vi).about,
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

#[derive(Clone)]
struct SearchHitsCache {
    query: String,
    vi: bool,
    hits: Vec<SearchHit>,
}

pub(crate) fn search_hits_cached(ui: &Ui, query: &str, vi: bool) -> Vec<SearchHit> {
    let id = Id::new("settings-search-hits");
    if let Some(c) = ui.data(|d| d.get_temp::<SearchHitsCache>(id)) {
        if c.vi == vi && c.query == query {
            return c.hits;
        }
    }
    let hits = search_hits(query, vi);
    ui.data_mut(|d| {
        d.insert_temp(
            id,
            SearchHitsCache {
                query: query.to_owned(),
                vi,
                hits: hits.clone(),
            },
        )
    });
    hits
}

pub(crate) fn search_hits(query: &str, vi: bool) -> Vec<SearchHit> {
    let q = fold(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(SearchHit, bool)> = Vec::new();
    for (page, label, keys, section, anchor) in SEARCH_ENTRIES {
        let name = label(Language::from_vi(vi).text());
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
    fn search_hits_about_update_entry_carries_update_anchor() {
        let vi = search_hits("cap nhat", true);
        assert!(vi.iter().any(|hit| {
            hit.title == "Cập nhật"
                && hit.group == "Giới thiệu"
                && hit.section == SettingsSection::None
                && hit.anchor == "about.updates"
        }));
        let en = search_hits("update", false);
        assert!(en.iter().any(|hit| {
            hit.title == "Update"
                && hit.group == "About"
                && hit.section == SettingsSection::None
                && hit.anchor == "about.updates"
        }));
    }

    #[test]
    fn search_hits_about_advanced_entries_open_about_advanced_section() {
        let vi = search_hits("chuan doan", true);
        assert!(vi.iter().any(|hit| {
            hit.title == "Sao chép thông tin chẩn đoán"
                && hit.group == "Giới thiệu"
                && hit.section == SettingsSection::AboutAdvanced
                && hit.anchor == "about.advanced"
        }));
        let en = search_hits("diagnostics", false);
        assert!(en.iter().any(|hit| {
            hit.title == "Copy diagnostics"
                && hit.group == "About"
                && hit.section == SettingsSection::AboutAdvanced
                && hit.anchor == "about.advanced"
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

use super::{fold, group_label};
use crate::i18n::{search_keys as keys, Text};
use crate::ui::toolbar::*;

type SearchLabel = fn(&Text) -> &'static str;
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
        |t| t.sec_app,
        crate::i18n::SEARCH_KEYS_GENERAL,
        SettingsSection::None,
        "general.top",
    ),
    (
        0,
        |t| t.search_start_with_windows,
        keys::START_WITH_WINDOWS,
        SettingsSection::None,
        "general.startup",
    ),
    (
        0,
        |t| t.search_icon_visibility,
        keys::ICON_VISIBILITY,
        SettingsSection::None,
        "general.icons",
    ),
    (
        0,
        |t| t.search_when_closing,
        keys::WHEN_CLOSING,
        SettingsSection::None,
        "general.close",
    ),
    (
        0,
        |t| t.search_always_on_top,
        keys::ALWAYS_ON_TOP,
        SettingsSection::None,
        "general.topmost",
    ),
    (
        0,
        |t| t.search_self_capture,
        keys::SELF_CAPTURE,
        SettingsSection::GeneralAdvanced,
        "general.self_capture",
    ),
    (
        0,
        |t| t.search_appearance,
        keys::APPEARANCE,
        SettingsSection::None,
        "general.appearance",
    ),
    (
        0,
        |t| t.search_theme,
        keys::THEME,
        SettingsSection::None,
        "general.theme",
    ),
    (
        0,
        |t| t.search_font,
        keys::FONT,
        SettingsSection::None,
        "general.font",
    ),
    (
        0,
        |t| t.search_motion,
        keys::MOTION,
        SettingsSection::None,
        "general.motion",
    ),
    (
        0,
        |t| t.sec_memory,
        keys::MEMORY,
        SettingsSection::None,
        "general.memory",
    ),
    (
        0,
        |t| t.sec_effects,
        keys::EFFECTS_AND_SOUNDS,
        SettingsSection::Effects,
        "general.effects",
    ),
    (
        1,
        |t| t.format,
        keys::PHOTO,
        SettingsSection::None,
        "photo.format",
    ),
    (
        1,
        |t| t.auto_save,
        keys::AUTO_SAVE,
        SettingsSection::None,
        "photo.autosave",
    ),
    (
        1,
        |t| t.search_image_quality,
        keys::IMAGE_QUALITY,
        SettingsSection::None,
        "photo.quality",
    ),
    (
        1,
        |t| t.search_capture_on_release,
        keys::CAPTURE_ON_RELEASE,
        SettingsSection::PhotoAdvanced,
        "photo.release",
    ),
    (
        1,
        |t| t.search_clipboard_protection,
        keys::CLIPBOARD_PROTECTION,
        SettingsSection::None,
        "photo.clipboard",
    ),
    (
        1,
        |t| t.search_snap_to_windows,
        keys::SNAP_TO_WINDOWS,
        SettingsSection::PhotoAdvanced,
        "photo.snap",
    ),
    (
        2,
        |t| t.sec_smoothness,
        keys::SMOOTHNESS,
        SettingsSection::None,
        "video.smooth",
    ),
    (
        2,
        |t| t.search_record_video,
        keys::RECORD_VIDEO,
        SettingsSection::None,
        "video.top",
    ),
    (
        2,
        |t| t.search_audio,
        keys::AUDIO,
        SettingsSection::None,
        "video.audio",
    ),
    (
        2,
        |t| t.outputs_title,
        keys::OUTPUTS_LIST,
        SettingsSection::None,
        "video.outputs",
    ),
    (
        2,
        |t| t.search_export_configuration,
        keys::EXPORT_CONFIGURATION,
        SettingsSection::None,
        "video.export",
    ),
    (
        2,
        |t| t.search_quick_quality,
        keys::QUICK_QUALITY,
        SettingsSection::None,
        "video.quality",
    ),
    (
        2,
        |t| t.search_keep_source_after_export,
        keys::KEEP_SOURCE_AFTER_EXPORT,
        SettingsSection::VideoAdvanced,
        "video.keep",
    ),
    (
        3,
        |t| t.sec_image_folder,
        keys::STORAGE,
        SettingsSection::None,
        "storage.image_folder",
    ),
    (
        3,
        |t| t.sec_video_folder,
        keys::VIDEO_FOLDER,
        SettingsSection::None,
        "storage.video_folder",
    ),
    (
        3,
        |t| t.sec_file_name,
        keys::FILE_NAME,
        SettingsSection::None,
        "storage.template",
    ),
    (
        3,
        |t| t.search_name_template,
        keys::NAME_TEMPLATE,
        SettingsSection::None,
        "storage.template",
    ),
    (
        4,
        |t| t.search_shortcuts_2,
        keys::SHORTCUTS_2,
        SettingsSection::None,
        "shortcuts.top",
    ),
    (
        5,
        |t| t.sec_notifications,
        keys::NOTIFICATIONS_PAGE,
        SettingsSection::None,
        "notifications.top",
    ),
    (
        5,
        |t| t.success_notifications,
        keys::NOTIFICATIONS,
        SettingsSection::None,
        "notifications.success",
    ),
    (
        5,
        |t| t.sounds,
        keys::SOUNDS,
        SettingsSection::None,
        "notifications.sounds",
    ),
    (
        6,
        |t| t.search_about,
        keys::ABOUT,
        SettingsSection::None,
        "about.top",
    ),
    (
        6,
        |t| t.update,
        keys::ABOUT_UPDATE,
        SettingsSection::None,
        "about.updates",
    ),
    (
        6,
        |t| t.ffmpeg_section,
        keys::FFMPEG,
        SettingsSection::None,
        "about.ffmpeg",
    ),
    (
        6,
        |t| t.logs_folder,
        keys::ABOUT_LOGS,
        SettingsSection::AboutAdvanced,
        "about.advanced",
    ),
    (
        6,
        |t| t.copy_diagnostics,
        keys::ABOUT_DIAGNOSTICS,
        SettingsSection::AboutAdvanced,
        "about.advanced",
    ),
    (
        6,
        |t| t.technical_info,
        keys::ABOUT_TECHNICAL,
        SettingsSection::AboutAdvanced,
        "about.advanced",
    ),
];

#[derive(Clone, Copy)]
pub(crate) struct SearchHit {
    pub page: usize,
    pub group: &'static str,
    pub title: &'static str,
    pub section: SettingsSection,
    pub anchor: &'static str,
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
    let hits = super::search_hits(query, vi);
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

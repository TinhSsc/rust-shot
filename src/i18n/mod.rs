mod en;
mod vi;
#[derive(Clone, Copy)]
pub struct Text {
    pub pause: &'static str,
    pub resume: &'static str,
    pub paused: &'static str,
    pub saving: &'static str,
    pub keys_short: &'static str,
    pub back: &'static str,
    pub photo: &'static str,
    pub video: &'static str,
    pub shot: &'static str,
    pub record: &'static str,
    pub quit: &'static str,
    pub pictures: &'static str,
    pub videos: &'static str,
    pub open: &'static str,
    pub stop: &'static str,
    pub active: &'static str,
    pub lang_vi: &'static str,
    pub lang_en: &'static str,

    pub screen: &'static str,
    pub scope_region: &'static str,
    pub scope_window: &'static str,
    pub scope_monitor: &'static str,
    pub folders: &'static str,
    pub options: &'static str,
    pub hide: &'static str,
    pub drag: &'static str,
    pub drag_video: &'static str,
    pub start: &'static str,
    pub snap: &'static str,
    pub reset: &'static str,

    pub reveal: &'static str,

    pub saved: &'static str,
    pub copied: &'static str,
    pub uncopied: &'static str,
    pub save_fail: &'static str,
    pub read_fail: &'static str,
    pub capture_fail: &'static str,
    pub ffmpeg_fail: &'static str,
    pub timeout: &'static str,
    pub recorded: &'static str,
    pub interrupted: &'static str,
    pub help: &'static str,
    pub overlay_error: &'static str,

    pub notice_photo: &'static str,
    pub notice_photo_fail: &'static str,
    pub notice_error: &'static str,
    pub notice_copied: &'static str,
    pub notice_unsaved: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub enum Language {
    Vi,
    #[default]
    En,
}
impl Language {
    pub fn text(self) -> &'static Text {
        match self {
            Self::Vi => &vi::TEXT,
            Self::En => &en::TEXT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_are_complete() {
        for t in [Language::En.text(), Language::Vi.text()] {
            assert!([
                t.pause,
                t.resume,
                t.paused,
                t.saving,
                t.keys_short,
                t.back,
                t.photo,
                t.video,
                t.shot,
                t.record,
                t.quit,
                t.pictures,
                t.videos,
                t.open,
                t.stop,
                t.active,
                t.lang_vi,
                t.lang_en,
                t.screen,
                t.scope_region,
                t.scope_window,
                t.scope_monitor,
                t.folders,
                t.options,
                t.hide,
                t.drag,
                t.drag_video,
                t.start,
                t.snap,
                t.reset,
                t.reveal,
                t.saved,
                t.copied,
                t.uncopied,
                t.save_fail,
                t.read_fail,
                t.capture_fail,
                t.ffmpeg_fail,
                t.timeout,
                t.recorded,
                t.interrupted,
                t.help,
                t.overlay_error,
                t.notice_photo,
                t.notice_photo_fail,
                t.notice_error,
                t.notice_copied,
                t.notice_unsaved,
            ]
            .iter()
            .all(|s| !s.trim().is_empty()));
        }
    }
}

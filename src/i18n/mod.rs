mod en;
pub mod labels;
pub mod messages;
mod vi;
macro_rules! text {
    ($($field:ident),* $(,)?) => {
        #[derive(Clone, Copy)]
        pub struct Text {
            $(pub $field: &'static str,)*
        }
        impl Text {
            #[cfg(test)]
            pub fn all(&self) -> Vec<&'static str> {
                vec![$(self.$field),*]
            }
        }
    };
}
text! {
    pause,
    resume,
    paused,
    saving,
    keys_short,
    back,
    photo,
    video,
    shot,
    record,
    quit,
    pictures,
    videos,
    open,
    stop,
    active,
    lang_vi,
    lang_en,
    screen,
    scope_region,
    scope_window,
    scope_monitor,
    folders,
    options,
    hide,
    drag,
    drag_video,
    start,
    snap,
    reset,
    reveal,
    saved,
    copied,
    uncopied,
    save_fail,
    read_fail,
    capture_fail,
    ffmpeg_fail,
    timeout,
    recorded,
    interrupted,
    help,
    overlay_error,
    notice_photo,
    notice_photo_fail,
    notice_error,
    notice_copied,
    notice_unsaved,
    recover_video_failed,
    changes_saved,
    unfinished_recording,
    re_exported,
    video_saved,
    export_set_applied,
    outputs,
    invalid_export_set,
    test_image_cancelled,
    release_to_capture,
    save_changes_failed,
    four_pending_images,
    unable_to_capture,
    videos_saved,
    saved_short,
    unknown_error,
    video_save_failed,
    captured_not_saved,
    saved_and_copied,
    saved_copy_failed,
    copied_save_failed,
    busy_processing_files,
    file_moved_opening_folder,
    no_valid_path,
    missing,
    off,
    same_as,
    assign_shortcut,
    clear_shortcut,
    restore_default,
    enable_disable_shortcut,
    assign_key,
    press_combination,
    register_blocked,
    key_unsupported,
    undone,
    expand,
    collapse,
    more,
    cancel,
    save_failed,
    try_saving_another_file,
    audio,
    notice_minimize,
    close,
    retry,
    reselect,
    copy,
    retry_copy,
    save_image,
    save_as,
    open_video,
    open_image,
    copy_path,
    reveal_path,
    open_path,
    waiting_notices,
    open_notice,
    stop_save_hide,
    stop_save_quit,
    back_to_recording,
    toast_defaults_restored,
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
    pub fn from_vi(vi: bool) -> Self {
        if vi {
            Self::Vi
        } else {
            Self::En
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_are_complete() {
        for t in [Language::En.text(), Language::Vi.text()] {
            for s in t.all() {
                assert!(!s.trim().is_empty());
            }
        }
    }
}

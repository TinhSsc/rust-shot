use crate::settings::preferences::Preferences;

pub(super) fn app_modified(p: &Preferences) -> bool {
    let d = Preferences::default();
    p.lang != d.lang
        || p.icon_visibility != d.icon_visibility
        || p.on_close != d.on_close
        || p.always_on_top != d.always_on_top
        || p.startup != d.startup
}

pub(super) fn reset_app(p: &mut Preferences) {
    let d = Preferences::default();
    p.lang = d.lang;
    p.icon_visibility = d.icon_visibility;
    p.on_close = d.on_close;
    p.always_on_top = d.always_on_top;
    p.startup = d.startup;
}

pub(super) fn appearance_modified(p: &Preferences) -> bool {
    let d = Preferences::default();
    p.theme != d.theme
        || p.font != d.font
        || p.motion != d.motion
        || p.auto_fold != d.auto_fold
        || p.pinned != d.pinned
}

pub(super) fn reset_appearance(p: &mut Preferences) {
    let d = Preferences::default();
    p.theme = d.theme;
    p.font = d.font;
    p.motion = d.motion;
    p.reduce_motion = d.reduce_motion;
    p.auto_fold = d.auto_fold;
    p.pinned = d.pinned;
}

pub(super) fn memory_modified(p: &Preferences) -> bool {
    let d = Preferences::default();
    p.remember_position != d.remember_position
        || p.remember_area != d.remember_area
        || p.remember_mode != d.remember_mode
}

pub(super) fn reset_memory(p: &mut Preferences) {
    let d = Preferences::default();
    p.remember_position = d.remember_position;
    p.remember_area = d.remember_area;
    p.remember_mode = d.remember_mode;
}

pub(super) fn photo_format_modified(p: &Preferences) -> bool {
    let d = Preferences::default();
    p.format != d.format || p.quality != d.quality
}

pub(super) fn reset_photo_format(p: &mut Preferences) {
    let d = Preferences::default();
    p.format = d.format;
    p.quality = d.quality;
}

pub(super) fn invalid_name_chars(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_resets_are_scoped_and_track_modified() {
        let mut p = Preferences::default();
        assert!(!app_modified(&p) && !appearance_modified(&p) && !memory_modified(&p));
        p.startup = true;
        p.theme = 2;
        p.remember_area = false;
        assert!(app_modified(&p) && appearance_modified(&p) && memory_modified(&p));
        reset_app(&mut p);
        assert!(!app_modified(&p));
        assert!(appearance_modified(&p) && memory_modified(&p));
        reset_appearance(&mut p);
        reset_memory(&mut p);
        assert!(!appearance_modified(&p) && !memory_modified(&p));
    }

    #[test]
    fn invalid_name_chars_flags_windows_reserved_punctuation() {
        assert!(invalid_name_chars("{prefix}/bad"));
        assert!(invalid_name_chars("a:b"));
        assert!(!invalid_name_chars("{prefix}-{session}-{index}.{ext}"));
    }
}

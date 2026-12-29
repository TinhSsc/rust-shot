use super::*;

#[test]
fn show_explicit_request_wakes_without_drag() {
    assert!(shell::should_wake_hidden(&shell::Action::Show, false));
    assert!(!shell::should_wake_hidden(&shell::Action::Show, true));
}

#[test]
fn hidden_hotkey_wakes_window_unless_dragging() {
    assert!(shell::should_wake_hidden(
        &shell::Action::Key(34078757),
        false
    ));
    assert!(shell::should_wake_hidden(
        &shell::Action::HotkeyOpen(crate::Mode::Photo),
        false
    ));
    assert!(shell::should_wake_hidden(
        &shell::Action::HotkeyVideoKey,
        false
    ));
    assert!(!shell::should_wake_hidden(
        &shell::Action::Key(34078757),
        true
    ));
    assert!(!shell::should_wake_hidden(
        &shell::Action::Captured(1, crate::Region::default()),
        false
    ));
}

#[test]
fn repeated_hotkey_actions_keep_temp_open() {
    assert!(temp_open_after_show(true, true, false));
    assert!(temp_open_after_show(false, true, true));
    assert!(!temp_open_after_show(false, true, false));
    assert!(!temp_open_after_show(true, false, false));
}

#[test]
fn overlay_excluded_needs_request_and_all_hwnds() {
    assert!(crate::platform::overlay::resolved_excluded(
        true,
        [true, true, true]
    ));
    assert!(!crate::platform::overlay::resolved_excluded(
        true,
        [true, false, true]
    ));
    assert!(!crate::platform::overlay::resolved_excluded(
        false,
        [true, true, true]
    ));
}

#[test]
fn self_capture_keeps_nav_visible_during_video() {
    assert!(!frame::hide_nav_during_video(false, true, true));
    assert!(frame::hide_nav_during_video(false, false, true));
    assert!(!frame::hide_nav_during_video(true, false, true));
    assert!(!frame::hide_nav_during_video(false, false, false));
}

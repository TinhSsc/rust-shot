use super::*;

#[test]
fn close_action_follows_on_close_preference_and_restore_path() {
    assert_eq!(
        close_action(CloseAction::Hide, true),
        WindowAction::HideWindow
    );
    assert_eq!(
        close_action(CloseAction::Hide, false),
        WindowAction::RequestExit
    );
    assert_eq!(
        close_action(CloseAction::Quit, true),
        WindowAction::RequestExit
    );
    assert_eq!(
        close_action(CloseAction::Quit, false),
        WindowAction::RequestExit
    );
}

#[test]
fn close_reply_allows_ready_quit_without_cancelling_again() {
    assert_eq!(close_reply(false, false), CloseReply::Handle);
    assert_eq!(close_reply(false, true), CloseReply::Handle);
    assert_eq!(close_reply(true, true), CloseReply::Wait);
    assert_eq!(close_reply(true, false), CloseReply::Allow);
}

#[test]
fn close_reply_after_confirm_does_not_repeat_quit_request_and_respects_timeout() {
    assert_eq!(
        close_reply_after_confirm(false, true, true, false),
        CloseReply::Wait
    );
    assert_eq!(
        close_reply_after_confirm(false, false, true, false),
        CloseReply::Wait
    );
    assert_eq!(
        close_reply_after_confirm(false, true, false, false),
        CloseReply::Handle
    );
    assert_eq!(
        close_reply_after_confirm(true, true, false, false),
        CloseReply::Wait
    );
    assert_eq!(
        close_reply_after_confirm(true, true, false, true),
        CloseReply::Allow
    );
    assert_eq!(
        close_reply_after_confirm(true, false, false, false),
        CloseReply::Allow
    );
}

#[test]
fn show_effect_focuses_when_restoring_from_hidden_and_restores_minimized() {
    assert_eq!(show_effect(false, false), ShowEffect::None);
    assert_eq!(show_effect(true, false), ShowEffect::Focus);
    assert_eq!(show_effect(false, true), ShowEffect::Restore);
    assert_eq!(show_effect(true, true), ShowEffect::Restore);
}

#[test]
fn resolve_visibility_distinguishes_user_hidden_and_temp_auto_hide() {
    assert_eq!(resolve_visibility(false, false, false), Visibility::Visible);
    assert_eq!(resolve_visibility(false, true, true), Visibility::Visible);
    assert_eq!(
        resolve_visibility(true, true, false),
        Visibility::Hidden(VisibilityIntent::UserHidden)
    );
    assert_eq!(
        resolve_visibility(true, false, true),
        Visibility::Hidden(VisibilityIntent::TempAutoHide)
    );
    assert_eq!(
        resolve_visibility(true, false, false),
        Visibility::Hidden(VisibilityIntent::UserHidden)
    );
}

#[test]
fn icon_state_priority_recording_hidden_open() {
    let visible = Visibility::Visible;
    let user_hidden = Visibility::Hidden(VisibilityIntent::UserHidden);
    let temp = Visibility::Hidden(VisibilityIntent::TempAutoHide);
    assert_eq!(
        icon_state(user_hidden, true, Activity::Recording),
        IconState::Recording
    );
    assert_eq!(
        icon_state(user_hidden, false, Activity::Paused),
        IconState::Recording
    );
    assert_eq!(
        icon_state(visible, false, Activity::Recording),
        IconState::Recording
    );
    assert_eq!(
        icon_state(visible, false, Activity::Saving),
        IconState::Open
    );
    assert_eq!(icon_state(visible, true, Activity::Idle), IconState::Hidden);
    assert_eq!(
        icon_state(user_hidden, false, Activity::Idle),
        IconState::Hidden
    );
    assert_eq!(icon_state(visible, false, Activity::Idle), IconState::Open);
    assert_eq!(icon_state(temp, false, Activity::Idle), IconState::Open);
}

#[test]
fn can_hide_requires_tray_or_show_hotkey() {
    assert!(can_hide(true, false));
    assert!(can_hide(false, true));
    assert!(can_hide(true, true));
    assert!(!can_hide(false, false));
}

#[test]
fn activity_prefers_recovering_saving_paused_recording_countdown() {
    assert_eq!(
        activity(true, Some((false, false)), true, true, true),
        Activity::Recovering
    );
    assert_eq!(
        activity(true, Some((true, true)), true, false, true),
        Activity::Saving
    );
    assert_eq!(
        activity(true, Some((true, false)), true, false, true),
        Activity::Paused
    );
    assert_eq!(
        activity(true, Some((false, false)), true, false, true),
        Activity::Recording
    );
    assert_eq!(activity(true, None, true, false, true), Activity::Countdown);
    assert_eq!(
        activity(false, None, true, false, true),
        Activity::Capturing
    );
    assert_eq!(
        activity(false, None, false, false, true),
        Activity::Selecting
    );
    assert_eq!(activity(false, None, false, false, false), Activity::Idle);
}

#[test]
fn tray_status_priority_attention_saving_paused_recording_visibility() {
    let visible = Visibility::Visible;
    let hidden = Visibility::Hidden(VisibilityIntent::UserHidden);
    assert_eq!(
        tray_status(hidden, Activity::Recording, true),
        TrayStatus::NeedsAttention
    );
    assert_eq!(
        tray_status(visible, Activity::Saving, false),
        TrayStatus::Saving
    );
    assert_eq!(
        tray_status(visible, Activity::Paused, false),
        TrayStatus::Paused
    );
    assert_eq!(
        tray_status(visible, Activity::Recording, false),
        TrayStatus::Recording
    );
    assert_eq!(
        tray_status(hidden, Activity::Idle, false),
        TrayStatus::Hidden
    );
    assert_eq!(
        tray_status(visible, Activity::Idle, false),
        TrayStatus::Ready
    );
    assert_eq!(
        tray_status(visible, Activity::Selecting, false),
        TrayStatus::Ready
    );
}

#[test]
fn exit_plan_matrix_covers_every_activity() {
    let sig = |activity, pending_photo, failed_video| ExitSignals {
        activity,
        pending_photo,
        failed_video,
    };
    assert_eq!(
        exit_plan(sig(Activity::Idle, false, false)),
        ExitPlan::ExitNow
    );
    assert_eq!(
        exit_plan(sig(Activity::Selecting, false, false)),
        ExitPlan::ExitNow
    );
    assert_eq!(
        exit_plan(sig(Activity::Countdown, false, false)),
        ExitPlan::ExitNow
    );
    assert_eq!(
        exit_plan(sig(Activity::Capturing, false, false)),
        ExitPlan::WaitForWork
    );
    assert_eq!(
        exit_plan(sig(Activity::Saving, false, false)),
        ExitPlan::WaitForWork
    );
    assert_eq!(
        exit_plan(sig(Activity::Recovering, false, false)),
        ExitPlan::WaitForWork
    );
    assert_eq!(
        exit_plan(sig(Activity::Recording, false, false)),
        ExitPlan::ConfirmStopAndSave
    );
    assert_eq!(
        exit_plan(sig(Activity::Paused, false, false)),
        ExitPlan::ConfirmStopAndSave
    );
    assert_eq!(
        exit_plan(sig(Activity::Idle, true, false)),
        ExitPlan::ConfirmStopAndSave
    );
    assert_eq!(
        exit_plan(sig(Activity::Idle, false, true)),
        ExitPlan::ConfirmStopAndSave
    );
}

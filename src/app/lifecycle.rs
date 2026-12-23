use crate::settings::preferences::CloseAction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WindowAction {
    ShowWindow,
    HideWindow,
    ToggleWindow,
    RequestClose,
    RequestExit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum VisibilityIntent {
    UserHidden,
    TempAutoHide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Visibility {
    Visible,
    Hidden(VisibilityIntent),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Activity {
    Idle,
    Selecting,
    Countdown,
    Capturing,
    Recording,
    Paused,
    Saving,
    Recovering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayStatus {
    NeedsAttention,
    Saving,
    Paused,
    Recording,
    Hidden,
    Ready,
}

/// Colour state of the tray icon: only three states are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconState {
    Open,
    Hidden,
    Recording,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ExitPlan {
    ExitNow,
    ConfirmStopAndSave,
    WaitForWork,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ExitSignals {
    pub activity: Activity,
    pub pending_photo: bool,
    pub failed_video: bool,
}

/// Maps the `Khi đóng cửa sổ` preference to the concrete window action.
/// With no tray and no Show hotkey, hiding would strand the app, so it exits
/// (like closing and reopening the app) instead.
pub(super) fn close_action(on_close: CloseAction, can_restore_ui: bool) -> WindowAction {
    match on_close {
        CloseAction::Hide if can_restore_ui => WindowAction::HideWindow,
        CloseAction::Hide | CloseAction::Quit => WindowAction::RequestExit,
    }
}

/// How the frame loop answers a pending window close request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CloseReply {
    /// Let the window close now: quit was requested and no job is running.
    Allow,
    /// Cancel the close and wait for the running job to finish.
    Wait,
    /// Cancel the close and route it through the close preference.
    Handle,
}

pub(super) fn close_reply(quitting: bool, busy: bool) -> CloseReply {
    match (quitting, busy) {
        (true, false) => CloseReply::Allow,
        (true, true) => CloseReply::Wait,
        (false, _) => CloseReply::Handle,
    }
}

/// Guards a repeated `close_requested` while the quit confirmation is already
/// on screen, and lets an explicit quit finish even when a background job is
/// stuck. Without this, `CancelClose` keeps the close flag set and every frame
/// re-runs `request_quit()`, so the app can never close.
pub(super) fn close_reply_after_confirm(
    quitting: bool,
    busy: bool,
    confirming: bool,
    timed_out: bool,
) -> CloseReply {
    if quitting && (!busy || timed_out) {
        return CloseReply::Allow;
    }
    if confirming {
        return CloseReply::Wait;
    }
    close_reply(quitting, busy)
}

/// What showing the NAV must do to the native window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ShowEffect {
    /// Already visible: leave the window alone.
    None,
    /// Was hidden: show and activate, so a global hotkey really brings the NAV
    /// back to the foreground. Hotkey events arrive as `Action::Key`, which does
    /// not raise the window on its own, so this activation is essential.
    Focus,
    /// Was minimized: restore and activate.
    Restore,
}

pub(super) fn show_effect(hidden: bool, minimized: bool) -> ShowEffect {
    if minimized {
        ShowEffect::Restore
    } else if hidden {
        ShowEffect::Focus
    } else {
        ShowEffect::None
    }
}

/// Resolves the visibility state and its intent from the raw flags.
pub(super) fn resolve_visibility(hidden: bool, tray_hidden: bool, temp_open: bool) -> Visibility {
    if !hidden {
        return Visibility::Visible;
    }
    if tray_hidden {
        Visibility::Hidden(VisibilityIntent::UserHidden)
    } else if temp_open {
        Visibility::Hidden(VisibilityIntent::TempAutoHide)
    } else {
        Visibility::Hidden(VisibilityIntent::UserHidden)
    }
}

/// The window may only be hidden when the tray or a show hotkey can bring it back.
pub(super) fn can_hide(tray_available: bool, hotkey_show_ok: bool) -> bool {
    tray_available || hotkey_show_ok
}

/// Tray icon colour priority: recording (including paused) > hidden > open.
/// A temporary auto-open keeps the NAV visible, so it counts as open.
pub(super) fn icon_state(visibility: Visibility, minimized: bool, activity: Activity) -> IconState {
    if matches!(activity, Activity::Recording | Activity::Paused) {
        return IconState::Recording;
    }
    let user_hidden = matches!(visibility, Visibility::Hidden(VisibilityIntent::UserHidden));
    if minimized || user_hidden {
        IconState::Hidden
    } else {
        IconState::Open
    }
}

/// Derives the single active Activity from the app signals.
pub(super) fn activity(
    countdown: bool,
    recording: Option<(bool, bool)>,
    capturing: bool,
    recovering: bool,
    selecting: bool,
) -> Activity {
    if recovering {
        return Activity::Recovering;
    }
    if let Some((paused, stopped)) = recording {
        if stopped {
            return Activity::Saving;
        }
        if paused {
            return Activity::Paused;
        }
        return Activity::Recording;
    }
    if countdown {
        return Activity::Countdown;
    }
    if capturing {
        return Activity::Capturing;
    }
    if selecting {
        return Activity::Selecting;
    }
    Activity::Idle
}

/// Tray priority: attention > saving > paused > recording > hidden > ready.
pub(super) fn tray_status(
    visibility: Visibility,
    activity: Activity,
    needs_attention: bool,
) -> TrayStatus {
    if needs_attention {
        return TrayStatus::NeedsAttention;
    }
    match activity {
        Activity::Saving => TrayStatus::Saving,
        Activity::Paused => TrayStatus::Paused,
        Activity::Recording => TrayStatus::Recording,
        _ => match visibility {
            Visibility::Hidden(_) => TrayStatus::Hidden,
            Visibility::Visible => TrayStatus::Ready,
        },
    }
}

/// Decides how a quit request is handled for the current activity and pending data.
pub(super) fn exit_plan(signals: ExitSignals) -> ExitPlan {
    match signals.activity {
        Activity::Recording | Activity::Paused => ExitPlan::ConfirmStopAndSave,
        Activity::Capturing | Activity::Saving | Activity::Recovering => ExitPlan::WaitForWork,
        Activity::Idle | Activity::Selecting | Activity::Countdown => {
            if signals.pending_photo || signals.failed_video {
                ExitPlan::ConfirmStopAndSave
            } else {
                ExitPlan::ExitNow
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
}

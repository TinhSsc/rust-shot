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
mod tests;

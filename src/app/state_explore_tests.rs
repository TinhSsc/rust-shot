use super::lifecycle::{
    activity, can_hide, close_action, close_reply, exit_plan, icon_state, resolve_visibility,
    tray_status, Activity, CloseReply, ExitPlan, ExitSignals, IconState, TrayStatus, Visibility,
    WindowAction,
};
use crate::core::oracle::{save_failure_evidence, shrink_sequence, Rng};
use crate::settings::preferences::CloseAction;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SimEvent {
    StartCountdown,
    CancelCountdown,
    StartRecording,
    TogglePause,
    StopRecording,
    FinishSave,
    StartCapture,
    FinishCapture,
    ToggleSelect,
    CancelSelect,
    RecoveryToggle,
    HideRequested,
    ShowRequested,
    ToggleWindow,
    CloseRequested,
    QuitRequested,
    ToggleTray,
    ToggleHotkeyShow,
    RecoveryCleared,
    ToggleAttention,
    TogglePendingPhoto,
    ToggleFailedVideo,
    ToggleMode,
}

const ALL_EVENTS: &[SimEvent] = &[
    SimEvent::StartCountdown,
    SimEvent::CancelCountdown,
    SimEvent::StartRecording,
    SimEvent::TogglePause,
    SimEvent::StopRecording,
    SimEvent::FinishSave,
    SimEvent::StartCapture,
    SimEvent::FinishCapture,
    SimEvent::ToggleSelect,
    SimEvent::CancelSelect,
    SimEvent::RecoveryToggle,
    SimEvent::HideRequested,
    SimEvent::ShowRequested,
    SimEvent::ToggleWindow,
    SimEvent::CloseRequested,
    SimEvent::QuitRequested,
    SimEvent::ToggleTray,
    SimEvent::ToggleHotkeyShow,
    SimEvent::RecoveryCleared,
    SimEvent::ToggleAttention,
    SimEvent::TogglePendingPhoto,
    SimEvent::ToggleFailedVideo,
    SimEvent::ToggleMode,
];

#[derive(Clone, Debug, Default)]
struct SimState {
    mode_video: bool,
    countdown: bool,
    recording: Option<(bool, bool)>,
    capturing: bool,
    recovering: bool,
    selecting: bool,
    hidden: bool,
    tray_hidden: bool,
    temp_open: bool,
    minimized: bool,
    tray_ok: bool,
    hotkey_show_ok: bool,
    attention: bool,
    pending_photo: bool,
    failed_video: bool,
    quitting: bool,
    quit_close_requests: u32,
}

impl SimState {
    fn busy(&self) -> bool {
        self.countdown || self.recording.is_some() || self.capturing || self.recovering
    }

    fn activity(&self) -> Activity {
        activity(
            self.countdown,
            self.recording,
            self.capturing,
            self.recovering,
            self.selecting,
        )
    }

    fn visibility(&self) -> Visibility {
        resolve_visibility(self.hidden, self.tray_hidden, self.temp_open)
    }

    fn hide_if_restorable(&mut self) {
        let restore_ok = can_hide(self.tray_ok, self.hotkey_show_ok);
        if restore_ok && close_action(CloseAction::Hide, restore_ok) == WindowAction::HideWindow {
            self.hidden = true;
            self.tray_hidden = true;
            self.temp_open = false;
        }
    }

    fn show_now(&mut self) {
        self.hidden = false;
        self.tray_hidden = false;
        self.minimized = false;
        self.quitting = false;
    }
}

fn apply_event(s: &mut SimState, ev: SimEvent) {
    match ev {
        SimEvent::StartCountdown => {
            if s.recording.is_none() && !s.quitting {
                s.countdown = true;
                s.selecting = false;
            }
        }
        SimEvent::CancelCountdown => s.countdown = false,
        SimEvent::StartRecording => {
            if s.countdown {
                s.countdown = false;
                s.recording = Some((false, false));
                s.selecting = false;
            }
        }
        SimEvent::TogglePause => {
            if let Some((p, stopped)) = &mut s.recording {
                if !*stopped {
                    *p = !*p;
                }
            }
        }
        SimEvent::StopRecording => {
            if let Some((_, stopped)) = &mut s.recording {
                *stopped = true;
            }
        }
        SimEvent::FinishSave => {
            if matches!(s.recording, Some((_, true))) {
                s.recording = None;
                s.selecting = true;
            }
        }
        SimEvent::StartCapture => {
            if s.recording.is_none() && !s.countdown {
                s.capturing = true;
            }
        }
        SimEvent::FinishCapture => s.capturing = false,
        SimEvent::ToggleSelect => {
            if s.recording.is_none() && !s.countdown {
                s.selecting = !s.selecting;
            }
        }
        SimEvent::CancelSelect => s.selecting = false,
        SimEvent::RecoveryToggle => s.recovering = !s.recovering,
        SimEvent::HideRequested | SimEvent::ToggleWindow
            if ev != SimEvent::ToggleWindow || !s.hidden =>
        {
            let restore_ok = can_hide(s.tray_ok, s.hotkey_show_ok);
            if restore_ok && close_action(CloseAction::Hide, restore_ok) == WindowAction::HideWindow
            {
                s.hidden = true;
                s.tray_hidden = true;
                s.temp_open = false;
            }
        }
        SimEvent::ShowRequested | SimEvent::ToggleWindow => {
            s.hidden = false;
            s.tray_hidden = false;
            s.minimized = false;
            s.quitting = false;
        }
        SimEvent::CloseRequested => {
            s.quit_close_requests += 1;
            if close_reply(s.quitting, s.busy()) == CloseReply::Handle {
                let next = close_action(CloseAction::Hide, can_hide(s.tray_ok, s.hotkey_show_ok));
                if next == WindowAction::RequestExit {
                    s.quitting = true;
                }
            }
        }
        SimEvent::QuitRequested => s.quitting = true,
        SimEvent::ToggleTray => {
            s.tray_ok = !s.tray_ok;
            if !can_hide(s.tray_ok, s.hotkey_show_ok) {
                s.hidden = false;
                s.tray_hidden = false;
            }
        }
        SimEvent::ToggleHotkeyShow => {
            s.hotkey_show_ok = !s.hotkey_show_ok;
            if !can_hide(s.tray_ok, s.hotkey_show_ok) {
                s.hidden = false;
                s.tray_hidden = false;
            }
        }
        SimEvent::RecoveryCleared => s.recovering = false,
        SimEvent::ToggleAttention => s.attention = !s.attention,
        SimEvent::TogglePendingPhoto => s.pending_photo = !s.pending_photo,
        SimEvent::ToggleFailedVideo => s.failed_video = !s.failed_video,
        SimEvent::ToggleMode => s.mode_video = !s.mode_video,
    }
}

/// General lifecycle/tray/exit oracles from spec and lifecycle rules.
fn check_invariants(s: &SimState) -> Result<(), String> {
    let act = s.activity();
    if s.recovering && act != Activity::Recovering {
        return Err("recovering must dominate activity".into());
    }
    if let Some((paused, stopped)) = s.recording {
        let expected = if stopped {
            Activity::Saving
        } else if paused {
            Activity::Paused
        } else {
            Activity::Recording
        };
        if !s.recovering && act != expected {
            return Err(format!("recording ({paused},{stopped}) mapped to {act:?}"));
        }
    }
    if close_reply(s.quitting, s.busy()) == CloseReply::Allow && s.busy() {
        return Err("close allowed while busy work is running".into());
    }
    if s.quitting && !s.busy() && close_reply(s.quitting, s.busy()) != CloseReply::Allow {
        return Err("idle quit request was not allowed".into());
    }
    let plan = exit_plan(ExitSignals {
        activity: act,
        pending_photo: s.pending_photo,
        failed_video: s.failed_video,
    });
    if matches!(
        act,
        Activity::Recording
            | Activity::Paused
            | Activity::Capturing
            | Activity::Saving
            | Activity::Recovering
    ) && plan == ExitPlan::ExitNow
    {
        return Err(format!("exit_plan ExitNow during {act:?}"));
    }
    if (s.pending_photo || s.failed_video) && plan == ExitPlan::ExitNow {
        return Err("exit_plan ExitNow with pending_photo/failed_video".into());
    }
    let vis = s.visibility();
    if matches!(act, Activity::Recording | Activity::Paused)
        && icon_state(vis, false, act) != IconState::Recording
    {
        return Err("recording activity must produce recording icon".into());
    }
    if s.attention && tray_status(vis, act, true) != TrayStatus::NeedsAttention {
        return Err("attention flag must map to NeedsAttention tray".into());
    }
    if !can_hide(s.tray_ok, s.hotkey_show_ok) && s.hidden {
        return Err("hidden UI without tray or Show hotkey to restore it".into());
    }
    if close_action(CloseAction::Hide, can_hide(s.tray_ok, s.hotkey_show_ok))
        == WindowAction::RequestExit
        && can_hide(s.tray_ok, s.hotkey_show_ok)
    {
        return Err("RequestExit despite restorable UI".into());
    }
    Ok(())
}

fn run_sequence(seq: &[SimEvent]) -> Result<(), String> {
    let mut s = SimState {
        tray_ok: true,
        hotkey_show_ok: false,
        ..SimState::default()
    };
    for (idx, ev) in seq.iter().copied().enumerate() {
        apply_event(&mut s, ev);
        check_invariants(&s).map_err(|e| format!("step {idx} after {ev:?}: {e}; state={s:?}"))?;
    }
    // Recovery property: from every reachable state, standard cleanup events
    // must bring the app back to Idle and restorable visibility.
    let recovery_tail = [
        SimEvent::CancelCountdown,
        SimEvent::StopRecording,
        SimEvent::FinishSave,
        SimEvent::FinishCapture,
        SimEvent::RecoveryCleared,
        SimEvent::CancelSelect,
        SimEvent::ShowRequested,
    ];
    for ev in recovery_tail {
        apply_event(&mut s, ev);
    }
    if s.activity() != Activity::Idle {
        return Err(format!(
            "recovery sequence did not return to Idle: activity={:?} state={s:?}",
            s.activity()
        ));
    }
    Ok(())
}

#[test]
fn lifecycle_state_machine_explores_seeded_sequences_and_recovers() {
    for seed in 1..=32u64 {
        let mut rng = Rng::new(seed.wrapping_mul(0x517C_C1B7_2722_0A95));
        let seq: Vec<SimEvent> = (0..120)
            .map(|_| ALL_EVENTS[rng.below(ALL_EVENTS.len())])
            .collect();
        let run = |candidate: &[SimEvent]| {
            let res = catch_unwind(AssertUnwindSafe(|| run_sequence(candidate)));
            match res {
                Ok(Ok(())) => None,
                Ok(Err(msg)) => Some(msg),
                Err(_) => Some("panic in lifecycle state transition".into()),
            }
        };
        if let Some(first_reason) = run(&seq) {
            let mut shrink_fails = |cand: &[SimEvent]| run(cand).is_some();
            let minimal = shrink_sequence(&seq, 200, &mut shrink_fails);
            let repro_count = (0..3).filter(|_| run(&minimal).is_some()).count();
            let classification = if repro_count == 3 {
                "xac_nhan"
            } else {
                "nghi_ngo"
            };
            let path = save_failure_evidence(
                "lifecycle-explore",
                seed,
                &serde_json::json!({
                    "seed": seed,
                    "classification": classification,
                    "repro_of_3": repro_count,
                    "original_steps": seq.len(),
                    "minimal_sequence": format!("{minimal:?}"),
                    "first_reason": first_reason,
                }),
            );
            panic!(
                "ORACLE lifecycle FAIL [{classification}] seed={seed} repro={repro_count}/3 reason={first_reason}\nminimal={minimal:?}\nevidence={}",
                path.display()
            );
        }
    }
}

use super::*;
use crate::core::export::resolve;
use crate::features::recording::BranchState;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
type Statuses = Arc<Mutex<Vec<recording::BranchStatus>>>;
pub struct Video {
    pub id: u64,
    pub area: Region,
    pub control: recording::Control,
    pub path: PathBuf,
    pub plan: Option<resolve::ResolvedPlan>,
    pub statuses: Option<Statuses>,
    pub audio: Arc<Mutex<Option<recording::audio::Live>>>,
    pub audio_syncing: Arc<std::sync::atomic::AtomicBool>,
    pub audio_session: String,
}
#[derive(Default)]
pub struct Jobs {
    pub video: Option<Video>,
    pub photos: HashMap<u64, Region>,
    /// Window identity per pending photo job; missing means screen-region capture.
    pub photo_windows: HashMap<u64, u64>,
    /// Window identity waiting with a countdown in `pending`.
    pub pending_window: Option<u64>,
    pub next: u64,
    pub file_ops: usize,
    pub pending: Option<(Mode, Region, Instant, Preferences)>,
}
impl Jobs {
    pub fn status(&self) -> Option<recording::Snapshot> {
        self.video.as_ref().map(|v| {
            let mut s = v.control.snapshot();
            if !v.control.ready() && !s.stopped {
                s.elapsed = Duration::ZERO;
                s.paused = false;
            }
            s
        })
    }
    pub fn stop(&self) {
        if let Some(v) = &self.video {
            v.control.stop();
        }
    }
    pub fn saving_progress(&self) -> Option<(usize, usize)> {
        let statuses = self.video.as_ref()?.statuses.as_ref()?;
        let all = statuses.lock().ok()?;
        Some((
            all.iter().filter(|s| s.state == BranchState::Saved).count(),
            all.len(),
        ))
    }
    pub fn busy(&self) -> bool {
        self.video.is_some() || !self.photos.is_empty() || self.file_ops > 0
    }
}
pub(super) fn hide_when_exclusion_unavailable(excluded: bool, allow_self_capture: bool) -> bool {
    !excluded && !allow_self_capture
}

pub(super) fn photo_capture_hides_toolbar(allow_self_capture: bool) -> bool {
    !allow_self_capture
}

pub(super) fn restore_visible_after_capture(
    was_visible: bool,
    hidden: bool,
    minimized: bool,
) -> bool {
    was_visible && !hidden && !minimized
}

/// Waits until the hidden toolbar is no longer visible and at least two DWM
/// frames have been flushed, so the capture cannot pick up the stale frame.
pub(super) fn wait_for_clean_composite(toolbar_hidden: bool, hwnd: isize) {
    if toolbar_hidden {
        use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        for _ in 0..100 {
            if unsafe { IsWindowVisible(hwnd as windows_sys::Win32::Foundation::HWND) } == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    for _ in 0..2 {
        unsafe {
            windows_sys::Win32::Graphics::Dwm::DwmFlush();
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    unsafe {
        windows_sys::Win32::Graphics::Dwm::DwmFlush();
    }
}

/// Removes stale success/warning notices when a recording starts; errors,
/// pending decisions and tool notices stay visible.
pub(super) fn dismiss_notices_for_recording(notices: &mut Vec<crate::ui::toolbar::Notice>) {
    notices.retain(|n| {
        n.error
            || matches!(
                n.kind,
                crate::ui::toolbar::NoticeKind::Pending | crate::ui::toolbar::NoticeKind::Decision
            )
            || n.ffmpeg
            || n.shortcuts
    });
}

/// Marks a saved output as failed when audio muxing fails, keeping its video
/// path so the silent recording remains available for recovery.
pub(super) fn mark_mux_failure(result: &mut recording::OutputResult, reason: &str) -> bool {
    if result.state != BranchState::Saved {
        return false;
    }
    result.state = BranchState::Failed;
    result.error = Some(reason.to_owned());
    result.recoverable = true;
    true
}

impl App {
    /// Lock or sleep: cancel pending work, hide the UI, stop-and-save active
    /// sessions, and remember whether the window was visible.
    pub(super) fn session_lock(&mut self) {
        crate::logging::event("SESSION", "lock");
        self.was_visible_before_lock = !self.hidden;
        self.jobs.pending = None;
        self.jobs.pending_window = None;
        self.bar.countdown = None;
        self.anchor = None;
        self.bar.dragging = false;
        self.bar.selecting = false;
        if self.jobs.video.is_some() {
            self.stop_video();
        }
        self.tray_hidden = true;
        self.temp_open = false;
        self.hidden = true;
        self.minimized = false;
        self.overlay.hide();
        self.shell.bus.hide();
        self.window_visible = false;
    }

    /// Unlock or wake: restore the window if it was visible before the lock.
    pub(super) fn session_unlock(&mut self) {
        crate::logging::event("SESSION", "unlock");
        if self.was_visible_before_lock {
            self.window_action(lifecycle::WindowAction::ShowWindow);
        }
        self.was_visible_before_lock = false;
    }

    /// Shutdown, restart or logoff: stop-and-save within the time Windows allows.
    pub(super) fn session_ending(&mut self) {
        crate::logging::event("SESSION", "ending");
        self.jobs.pending = None;
        self.jobs.pending_window = None;
        self.bar.countdown = None;
        if self.jobs.video.is_some() {
            self.stop_video();
        }
        self.begin_quit();
    }

    /// Display or DPI change: invalidate cached geometry and clamp stored areas.
    pub(super) fn displays_changed(&mut self) {
        crate::platform::overlay::invalidate_displays();
        let screen = crate::platform::overlay::screen();
        self.overlay.screen = screen;
        if let Some((x, y)) = self.pos {
            let b = crate::platform::overlay::monitor_at_or_first(x, y).unwrap_or(screen);
            self.pos = Some((x.clamp(b.x, b.x + b.w - 1), y.clamp(b.y, b.y + b.h - 1)));
        }
        if let Some(r) = self.bar.selection {
            if r.intersection(screen) != Some(r) {
                self.bar.selection = None;
                self.anchor = None;
            }
        }
        if let Some(r) = self.bar.prefs.area {
            if r.intersection(screen) != Some(r) {
                self.bar.prefs.area = None;
            }
        }
    }

    pub(super) fn sync_audio(&mut self) {
        use std::sync::atomic::Ordering;
        let Some(v) = self.jobs.video.as_ref() else {
            return;
        };
        let current = &self.bar.prefs.video;
        let mic = self.bar.session_mic.unwrap_or(current.mic);
        let system = self.bar.session_system.unwrap_or(current.system_audio);
        let Ok(audio) = v.audio.try_lock() else {
            return;
        };
        let Some(live) = audio.as_ref() else {
            return;
        };
        let mut settings = current.clone();
        settings.mic = mic;
        settings.system_audio = system;
        let cfg = recording::audio::Config::from_settings(
            &settings,
            &v.audio_session,
            &std::env::temp_dir().join("rust-shot-audio"),
        );
        if live.matches_config(&cfg) {
            self.audio_sync_at = None;
            return;
        }
        // A failed source keeps being retried; throttle those retries so the
        // worker is not respawned every frame while the device stays missing.
        let retrying = (cfg.mic && live.error(recording::audio::Source::Mic).is_some())
            || (cfg.system_audio && live.error(recording::audio::Source::System).is_some());
        let now = Instant::now();
        if retrying && self.audio_sync_at.is_some_and(|at| now < at) {
            return;
        }
        if retrying {
            self.audio_sync_at = Some(now + Duration::from_secs(1));
        }
        drop(audio);
        // Syncing audio can block on WASAPI device start/stop and join the
        // capture thread indefinitely. Never do that on the UI thread: dispatch
        // to a single-flight worker and let the next frame pick up new settings.
        if v.audio_syncing
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        let audio = v.audio.clone();
        let syncing = v.audio_syncing.clone();
        std::thread::spawn(move || {
            if let Ok(mut g) = audio.lock() {
                if let Some(live) = g.as_mut() {
                    live.sync(&cfg);
                }
            }
            syncing.store(false, Ordering::Release);
        });
    }
    pub(super) fn hide_ui_for_photo_capture(&mut self) {
        self.bar.panel = Panel::None;
        self.bar.selecting = false;
        self.bar.capture_clean = true;
        if photo_capture_hides_toolbar(self.bar.prefs.allow_self_capture) {
            self.overlay.hide();
            self.overlay.commit();
            self.capture_restore_visible =
                restore_visible_after_capture(self.window_visible, self.hidden, self.minimized);
            self.capture_ui_hidden = true;
            self.shell.bus.hide();
            self.window_visible = false;
        }
        unsafe {
            windows_sys::Win32::Graphics::Dwm::DwmFlush();
        }
    }
    pub(super) fn restore_after_photo_capture(&mut self) {
        self.bar.capture_clean = false;
        if self.capture_ui_hidden {
            self.capture_ui_hidden = false;
            let visible = std::mem::take(&mut self.capture_restore_visible);
            if restore_visible_after_capture(visible, self.hidden, self.minimized) {
                self.window_visible = self.shell.bus.show_no_activate();
            }
        }
    }
    pub(super) fn request(&mut self, r: Region) {
        let mode = self.bar.mode;
        if self.jobs.pending.is_some()
            || mode == Mode::Photo && !self.jobs.photos.is_empty()
            || mode == Mode::Video && self.jobs.video.is_some()
        {
            return;
        }
        let window = self.bar.selection_window;
        if mode == Mode::Photo {
            if self.bar.prefs.remember_area && self.jobs.video.is_none() {
                self.bar.prefs.area = Some(r);
            }
            self.bar.selection = None;
        }
        let p = self.bar.prefs.clone();
        let seconds = if mode == Mode::Photo
            && (self.jobs.video.is_some() || self.bar.failed_video.is_some())
        {
            0
        } else if mode == Mode::Video {
            p.video.countdown_secs
        } else {
            p.delay
        };
        self.bar.panel = Panel::None;
        self.bar.selecting = false;
        self.anchor = None;
        self.tips.dismiss();
        if seconds == 0 {
            if mode == Mode::Photo {
                self.hide_ui_for_photo_capture();
            } else if !p.allow_self_capture {
                self.overlay.hide();
            }
            self.start(mode, r, p, window)
        } else {
            self.overlay.selection(Some(r));
            self.bar.expand_nav();
            self.bar.countdown = Some(seconds.into());
            self.jobs.pending_window = window;
            self.jobs.pending = Some((
                mode,
                r,
                Instant::now() + Duration::from_secs(seconds.into()),
                p,
            ))
        }
    }

    fn resolve_plan(
        &mut self,
        set: &crate::core::export::ExportSet,
        p: &Preferences,
        r: Region,
        id: u64,
        t: &crate::i18n::Text,
    ) -> Result<(resolve::ResolvedPlan, Statuses), String> {
        let session = format!("{}-{:x}", chrono::Local::now().format("%Y%m%d-%H%M%S"), id);
        let plan_sources = if self.bar.sources.len() > 1 && p.video.multi_source {
            self.bar.sources.areas()
        } else {
            vec![r]
        };
        let input = resolve::PlanInput {
            source: r,
            sources: plan_sources,
            source_fps: p.video.fps.max(1),
            dir: p.directories[1].clone(),
            prefix: p.prefix.clone(),
            session,
            probe: p.export.probe.clone(),
            source_mode: p.sources,
            merge_layout: p.merge_layout,
            vi: p.lang == crate::i18n::Language::Vi,
            intermediate: p.video.intermediate,
        };
        match resolve::resolve(set, &input) {
            Ok(pl) => {
                let st = recording::multi::statuses(&pl);
                Ok((pl, st))
            }
            Err(issues) => {
                let vi = p.lang == crate::i18n::Language::Vi;
                Err(issues
                    .iter()
                    .find(|i| i.is_error())
                    .map(|i| i.code.text(vi))
                    .unwrap_or_else(|| t.capture_fail.to_owned()))
            }
        }
    }
}

#[test]
fn independent_jobs() {
    let area = Region::between((0, 0), (500, 300)).unwrap();
    let mut jobs = Jobs {
        video: Some(Video {
            id: 1,
            control: Default::default(),
            area,
            path: "test.mp4".into(),
            plan: None,
            statuses: None,
            audio: Arc::new(Mutex::new(None)),
            audio_syncing: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            audio_session: "t".into(),
        }),
        ..Default::default()
    };
    jobs.photos
        .insert(2, Region::between((20, 20), (120, 120)).unwrap());
    jobs.stop();
    jobs.stop();
    assert!(jobs.status().unwrap().stopped);
    assert!(jobs.photos.remove(&2).is_some());
    assert!(jobs.busy());
    assert_eq!(jobs.video.as_ref().unwrap().area, area);
}

#[test]
fn photo_capture_hides_toolbar_unless_self_capture_enabled() {
    assert!(photo_capture_hides_toolbar(false));
    assert!(!photo_capture_hides_toolbar(true));
}

#[test]
fn restore_visibility_only_when_window_was_visible() {
    assert!(restore_visible_after_capture(true, false, false));
    assert!(!restore_visible_after_capture(false, false, false));
    assert!(!restore_visible_after_capture(true, true, false));
    assert!(!restore_visible_after_capture(true, false, true));
}

#[test]
fn mux_failure_marks_saved_output_failed_recoverable_and_keeps_video() {
    let path = std::env::temp_dir().join(format!(
        "rust-shot-mux-fail-{}.mp4",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::write(&path, b"video").unwrap();
    let mut results = vec![
        recording::OutputResult {
            output_id: "a".into(),
            path: path.clone(),
            state: BranchState::Saved,
            frames: 3,
            duplicated: 0,
            skipped: 0,
            error: None,
            recoverable: false,
            warnings: Vec::new(),
        },
        recording::OutputResult {
            output_id: "b".into(),
            path: path.clone(),
            state: BranchState::Failed,
            frames: 0,
            duplicated: 0,
            skipped: 0,
            error: Some("capture".into()),
            recoverable: false,
            warnings: Vec::new(),
        },
    ];
    assert!(mark_mux_failure(&mut results[0], "missing sound"));
    assert!(!mark_mux_failure(&mut results[1], "missing sound"));
    assert_eq!(results[0].state, BranchState::Failed);
    assert_eq!(results[0].error.as_deref(), Some("missing sound"));
    assert!(results[0].recoverable);
    assert_eq!(results[0].path, path);
    assert_eq!(results[1].state, BranchState::Failed);
    assert_eq!(results[1].error.as_deref(), Some("capture"));
    assert!(!results[1].recoverable);
    assert!(!mark_mux_failure(&mut results[0], "other"));
    assert_eq!(results[0].error.as_deref(), Some("missing sound"));
    assert_eq!(std::fs::read(&path).unwrap(), b"video");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn self_capture_keeps_app_visible_when_exclusion_unavailable() {
    assert!(!hide_when_exclusion_unavailable(false, true));
    assert!(hide_when_exclusion_unavailable(false, false));
    assert!(!hide_when_exclusion_unavailable(true, false));
}

#[test]
fn starting_recording_dismisses_old_notices_but_keeps_errors_and_pending() {
    use crate::ui::toolbar::{Notice, NoticeKind};
    let make = |kind: NoticeKind, error: bool| Notice {
        id: 1,
        kind,
        rows: Vec::new(),
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
        title: String::new(),
        message: String::new(),
        error,
        path: None,
        image: None,
        created: Instant::now(),
        remaining: Duration::ZERO,
        total: Duration::ZERO,
        shown: Duration::ZERO,
        count: 1,
        collapsed: false,
    };
    let mut notices = vec![
        make(NoticeKind::Success, false),
        make(NoticeKind::Warning, true),
        make(NoticeKind::Error, true),
        make(NoticeKind::Pending, false),
        make(NoticeKind::Decision, false),
    ];
    dismiss_notices_for_recording(&mut notices);
    assert_eq!(notices.len(), 4);
    assert!(notices
        .iter()
        .all(|n| n.error || matches!(n.kind, NoticeKind::Pending | NoticeKind::Decision)));
}

include!("session_start_1.rsinc");

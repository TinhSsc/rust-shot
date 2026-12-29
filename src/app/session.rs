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
        if audio
            .as_ref()
            .is_none_or(|live| live.matches_sources(mic, system))
        {
            return;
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
        let mut settings = current.clone();
        settings.mic = mic;
        settings.system_audio = system;
        let cfg = recording::audio::Config::from_settings(
            &settings,
            &v.audio_session,
            &std::env::temp_dir().join("rust-shot-audio"),
        );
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
        let p = &self.bar.prefs;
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
            if !p.allow_self_capture {
                self.overlay.hide();
            }
            self.start(mode, r, p.clone(), window)
        } else {
            self.overlay.selection(Some(r));
            self.bar.folded = false;
            self.bar.countdown = Some(seconds.into());
            self.jobs.pending_window = window;
            self.jobs.pending = Some((
                mode,
                r,
                Instant::now() + Duration::from_secs(seconds.into()),
                p.clone(),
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

    pub(super) fn start(&mut self, mode: Mode, r: Region, p: Preferences, window: Option<u64>) {
        let video = mode == Mode::Video;
        if video && self.jobs.video.is_some() {
            return;
        }
        if video && !crate::core::ffmpeg::ready() {
            crate::core::ffmpeg::prepare();
            self.bar.selection = Some(r);
            self.bar.selecting = true;
            self.bar.panel = Panel::None;
            self.ffmpeg_notice();
            return;
        }
        if !video
            && (self.jobs.photos.len()
                + self
                    .bar
                    .notices
                    .iter()
                    .filter(|n| n.error && n.image.is_some())
                    .count()
                >= 4)
        {
            self.error(self.bar.prefs.lang.text().four_pending_images.into());
            return;
        }
        let bus = self.shell.bus.clone();
        self.jobs.next += 1;
        let id = self.jobs.next;

        let t = p.lang.text();
        let path = p.path(mode, id);
        let control = recording::Control::default();
        let mut plan = None;
        let mut statuses = None;
        let audio_session = format!("{}-{id}", chrono::Local::now().format("%Y%m%d-%H%M%S"));
        let mut settings = p.video.clone();
        settings.mic = self.bar.session_mic.unwrap_or(settings.mic);
        let audio_cfg = recording::audio::Config::from_settings(
            &settings,
            &audio_session,
            &std::env::temp_dir().join("rust-shot-audio"),
        );
        let audio_live: Arc<Mutex<Option<recording::audio::Live>>> = Arc::new(Mutex::new(None));
        let audio_syncing = Arc::new(std::sync::atomic::AtomicBool::new(false));
        if video {
            self.feedback.saved = None;
            let set = p.export.draft.clone();
            match self.resolve_plan(&set, &p, r, id, t) {
                Ok((pl, st)) => {
                    plan = Some(pl);
                    statuses = Some(st);
                }
                Err(msg) => {
                    self.error(msg);
                    return;
                }
            }
            let primary = plan
                .as_ref()
                .map(|pl| pl.outputs[0].final_path.clone())
                .unwrap_or_else(|| path.clone());
            self.jobs.video = Some(Video {
                id,
                area: r,
                path: primary,
                control: control.clone(),
                plan: plan.clone(),
                statuses: statuses.clone(),
                audio: audio_live.clone(),
                audio_syncing: audio_syncing.clone(),
                audio_session: audio_session.clone(),
            });
            self.bar.folded = false;
            self.bar.idle_since = None;
        } else {
            if self.bar.failed_video.is_some() {
                self.bar.restore_video();
            }
            if let Some(v) = &self.jobs.video {
                self.bar.source = Some(v.area);
                self.bar.restore_video();
            }
            self.jobs.photos.insert(id, r);
            if let Some(hwnd) = window {
                self.jobs.photo_windows.insert(id, hwnd);
            }
        }
        if hide_when_exclusion_unavailable(self.overlay.excluded, self.bar.prefs.allow_self_capture)
        {
            self.hide();
        }
        std::thread::spawn(move || {
            unsafe {
                windows_sys::Win32::Graphics::Dwm::DwmFlush();
            }
            if video {
                let mut live = recording::audio::Live::new(
                    control.clone(),
                    audio_cfg.dir.clone(),
                    audio_cfg.session.clone(),
                );
                live.sync(&audio_cfg);
                if let Ok(mut g) = audio_live.lock() {
                    *g = Some(live);
                }
                match plan {
                    Some(pl) => {
                        let deferred = pl.mode == crate::features::export::RunMode::Deferred;
                        let statuses = statuses.unwrap_or_else(|| recording::multi::statuses(&pl));
                        let show_cursor = p.video.show_cursor;
                        let multi_sources = pl.sources.len() > 1;
                        let source_areas: Vec<Region> = if multi_sources {
                            pl.sources.clone()
                        } else {
                            vec![pl.source]
                        };
                        let mut capturers: Vec<Option<recording::Capturer>> = source_areas
                            .iter()
                            .map(|r| {
                                let area = Region {
                                    w: ((r.w.max(1) + 1) & !1).max(2),
                                    h: ((r.h.max(1) + 1) & !1).max(2),
                                    ..*r
                                };
                                let win = if multi_sources { None } else { window };
                                recording::Capturer::new(area, win, show_cursor).ok()
                            })
                            .collect();
                        let audio_meta: Vec<(
                            String,
                            crate::core::export::Container,
                            u32,
                            bool,
                            bool,
                        )> = pl
                            .outputs
                            .iter()
                            .filter(|o| o.audio)
                            .map(|o| {
                                (
                                    o.output_id.clone(),
                                    o.container,
                                    o.audio_kbps,
                                    o.audio_mono,
                                    o.audio_split,
                                )
                            })
                            .collect();
                        let out = if deferred {
                            let mut grab = |bmp: &mut crate::platform::bitmap::Bitmap| {
                                capturers
                                    .first_mut()
                                    .and_then(|c| c.as_mut())
                                    .is_some_and(|c| c.grab(bmp))
                            };
                            recording::deferred::record_with_keep(
                                pl,
                                control,
                                statuses,
                                *t,
                                &mut grab,
                                p.keep_source,
                            )
                        } else {
                            let mut grab = |i: usize, bmp: &mut crate::platform::bitmap::Bitmap| {
                                capturers
                                    .get_mut(i)
                                    .and_then(|c| c.as_mut())
                                    .is_some_and(|c| c.grab_region(source_areas[i], bmp))
                            };
                            recording::multi::run_sources(pl, control, statuses, *t, &mut grab)
                        };
                        let mut out = out;
                        let live = audio_live.lock().ok().and_then(|mut g| g.take());
                        if let Some(live) = live {
                            let tracks = live.stop();
                            if !tracks.is_empty() {
                                for result in &mut out.outputs {
                                    if result.state != recording::BranchState::Saved {
                                        continue;
                                    }
                                    if let Some((_, container, kbps, mono, _)) =
                                        audio_meta.iter().find(|(id, ..)| id == &result.output_id)
                                    {
                                        if recording::audio::mux(
                                            &result.path,
                                            &tracks,
                                            *container,
                                            *kbps,
                                            *mono,
                                            audio_cfg.split,
                                        )
                                        .is_err()
                                        {
                                            result.error = Some(t.missing_sound.to_owned());
                                            out.interrupted = true;
                                            crate::logging::event("AUDIO", "mux failed");
                                        }
                                    }
                                }
                            }
                        }
                        bus.send(Action::Session(id, out));
                    }
                    None => {
                        let result = recording::record(r, &path, control, &p.video, t, window);
                        let live = audio_live.lock().ok().and_then(|mut g| g.take());
                        if let Some(live) = live {
                            let tracks = live.stop();
                            if result.is_ok() && !tracks.is_empty() {
                                if let Err(e) = recording::audio::mux(
                                    &path,
                                    &tracks,
                                    crate::core::export::Container::Mp4,
                                    p.video.bitrate_kbps.min(192),
                                    false,
                                    false,
                                ) {
                                    crate::logging::event("AUDIO", &format!("mux failed: {e}"));
                                }
                            }
                        }
                        bus.send(Action::Video(id, result));
                    }
                }
            } else {
                let captured = match window {
                    Some(hwnd) => capture::screenshot_window(hwnd, r, t),
                    None => capture::screenshot(r, t),
                };
                let result = captured.map(|img| {
                    bus.send(Action::Captured(id, r));
                    capture::Output::deliver_with(
                        img,
                        p.save_image.then_some(path.as_path()),
                        p.copy,
                        p.clipboard_protect,
                        p.quality,
                    )
                });
                bus.send(Action::Photo(id, result));
            }
        });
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
fn self_capture_keeps_app_visible_when_exclusion_unavailable() {
    assert!(!hide_when_exclusion_unavailable(false, true));
    assert!(hide_when_exclusion_unavailable(false, false));
    assert!(!hide_when_exclusion_unavailable(true, false));
}

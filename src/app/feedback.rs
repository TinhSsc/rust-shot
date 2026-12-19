use super::*;
use crate::settings::preferences::Effects;
use std::sync::mpsc::{sync_channel, SyncSender};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Tick,
    Start,
    Pause,
    Resume,
    Stop,
    Shutter,
    Saved,
    Error,
}
impl Cue {
    fn priority(self) -> u8 {
        match self {
            Self::Error => 4,
            Self::Shutter => 2,
            Self::Saved => 1,
            _ => 3,
        }
    }
    fn enabled(self, p: &Effects) -> bool {
        p.sound
            && p.volume > 0
            && match self {
                Self::Tick => p.tick,
                Self::Start | Self::Stop => p.record,
                Self::Pause | Self::Resume => p.pause,
                Self::Shutter => p.shutter,
                Self::Saved => p.success,
                Self::Error => p.error,
            }
    }
}
#[derive(Default)]
pub struct Feedback {
    pub selected: Option<(Instant, Option<Region>)>,
    pub leaving: Option<(Instant, Option<Region>)>,
    pub shot: Option<(Region, Instant)>,
    pub saved: Option<(Region, Instant)>,
    pub last_photo: Option<u64>,
    pub tick: Option<u64>,
    pub snap: [Option<i32>; 2],
    pub edges: Vec<Region>,
    pub recording: Option<(u64, bool, bool)>,
    pub(super) snap_generation: u64,
    pub(super) snap_receiver: Option<std::sync::mpsc::Receiver<(u64, Vec<Region>)>>,
    pub(super) snap_scanned: Option<Instant>,
    last: Option<(Instant, u8)>,
    sender: Option<SyncSender<(Instant, Cue, u8)>>,
}
impl Feedback {
    pub fn play(&mut self, p: &Preferences, c: Cue) {
        let now = Instant::now();
        if !c.enabled(&p.effects)
            || self.last.is_some_and(|(at, priority)| {
                at.elapsed() < Duration::from_millis(250) && priority >= c.priority()
            })
        {
            return;
        }
        self.last = Some((now, c.priority()));
        let tx = self.sender.get_or_insert_with(|| {
            let (tx, rx) = sync_channel::<(Instant, Cue, u8)>(4);
            std::thread::spawn(move || {
                while let Ok(mut next) = rx.recv() {
                    for item in rx.try_iter() {
                        if item.1.priority() >= next.1.priority() {
                            next = item;
                        }
                    }
                    if next.0.elapsed() > Duration::from_millis(180) {
                        continue;
                    }
                    let wav = tone(next.1, next.2);
                    unsafe {
                        PlaySoundW(wav.as_ptr(), std::ptr::null_mut(), 6);
                    }
                }
            });
            tx
        });
        let _ = tx.try_send((now, c, p.effects.volume));
    }
}
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u8, module: *mut std::ffi::c_void, flags: u32) -> i32;
}
pub fn tone(c: Cue, volume: u8) -> Vec<u8> {
    let (first, second, ms) = match c {
        Cue::Tick => (840., 840., 60),
        Cue::Start => (560., 880., 150),
        Cue::Pause => (430., 430., 85),
        Cue::Resume => (660., 960., 120),
        Cue::Stop => (820., 480., 150),
        Cue::Shutter => (1450., 960., 140),
        Cue::Saved => (790., 1050., 160),
        Cue::Error => (390., 270., 175),
    };
    let bytes = ms * 32u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    for n in [16u32, 65537, 16000, 32000, 1048578] {
        wav.extend(n.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    let mut rng = 31u32;
    for i in 0..bytes / 2 {
        let j = i % (bytes / 4);
        let t = j as f32 / 16000.;
        let f = if i < bytes / 4 { first } else { second };
        let envelope = (j.min(bytes / 4 - j) as f32 / 80.).min(1.);
        let mut v = (t * f * std::f32::consts::TAU).sin();
        if c == Cue::Shutter {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            v = (v * 0.3 + rng as i32 as f32 / i32::MAX as f32) * (-115. * t).exp();
        }
        wav.extend(((v * envelope * volume.min(100) as f32 * 105.) as i16).to_le_bytes());
    }
    wav
}
impl App {
    pub(super) fn cue(&mut self, c: Cue) {
        let p = &self.bar.prefs;
        let recording = self.jobs.video.is_some()
            || self
                .jobs
                .pending
                .as_ref()
                .is_some_and(|v| v.0 == Mode::Video);
        if crate::settings::Settings::audio_available()
            && (p.video.mic || p.video.system_audio)
            && recording
        {
            return;
        }
        self.feedback.play(p, c);
    }
    pub(super) fn feedback_tick(&mut self) {
        let tick = self.bar.countdown.filter(|n| {
            *n > 0
                && self
                    .jobs
                    .pending
                    .as_ref()
                    .is_some_and(|v| v.0 == Mode::Video)
        });
        if self.feedback.tick != tick {
            self.feedback.tick = tick;
            if tick.is_some() {
                self.cue(Cue::Tick);
            }
        }
        if let Some(v) = &self.jobs.video {
            let s = v.control.snapshot();
            let state = (v.id, s.paused, s.stopped);
            if !v.control.ready() || self.feedback.recording == Some(state) {
                return;
            }
            let old = self.feedback.recording.replace(state);
            self.cue(if s.stopped {
                Cue::Stop
            } else if s.paused {
                Cue::Pause
            } else if old.is_some_and(|o| o.0 == state.0) {
                Cue::Resume
            } else {
                Cue::Start
            });
        }
    }
}
fn saved_color(ms: u128, motion: bool) -> u32 {
    use crate::core::theme::native;
    if motion && ms > 350 {
        let k = 500 - ms;
        u32::from_ne_bytes(
            native::SAVED
                .to_ne_bytes()
                .map(|c| (c as u128 * k / 150) as u8),
        )
    } else {
        native::SAVED
    }
}

#[test]
fn sound_defaults_and_pcm() {
    let mut p = Effects::default();
    assert!(!Cue::Shutter.enabled(&p));
    p.sound = true;
    p.shutter = true;
    assert!(Cue::Shutter.enabled(&p));
    assert_eq!(tone(Cue::Shutter, 50).len(), 44 + 140 * 32);
    assert!(tone(Cue::Start, 0)[44..].iter().all(|x| *x == 0));
}

impl Feedback {
    pub fn stop_motion(&mut self) {
        self.selected = None;
        self.leaving = None;
        self.shot = None;
        self.saved = None;
        self.tick = None;
    }
    pub fn snap_point(&mut self, (x, y): (i32, i32), scale: f32) -> (i32, i32) {
        let near = (scale * 6.).round() as i32;
        let far = (scale * 10.).round() as i32;
        for (i, value) in [x, y].into_iter().enumerate() {
            if self.snap[i].is_some_and(|s| (s - value).abs() <= far) {
                continue;
            }
            self.snap[i] = self
                .edges
                .iter()
                .filter(|r| {
                    if i == 0 {
                        y >= r.y - near && y <= r.y + r.h + near
                    } else {
                        x >= r.x - near && x <= r.x + r.w + near
                    }
                })
                .flat_map(|r| {
                    if i == 0 {
                        [r.x, r.x + r.w]
                    } else {
                        [r.y, r.y + r.h]
                    }
                })
                .filter(|e| (e - value).abs() <= near)
                .min_by_key(|e| (e - value).abs());
        }
        (self.snap[0].unwrap_or(x), self.snap[1].unwrap_or(y))
    }
}
impl App {
    pub(super) fn paint_effects(&mut self, ctx: &egui::Context, select: bool) {
        use crate::{core::theme::native, platform::overlay::Effects};
        let p = &self.bar.prefs;
        let e = &p.effects;
        let motion = !p.reduced_motion();
        let mut fx = Effects {
            opacity: 255,
            dragging: select && self.anchor.is_some(),
            ..Default::default()
        };
        let mut transient = false;
        let mut steady: Option<f32> = None;
        let phase = (ctx.input(|i| i.time) * 28.) as usize;
        if select {
            self.feedback.leaving = None;
            let (start, last) = self.feedback.selected.get_or_insert((Instant::now(), None));
            *last = self.bar.selection;
            if motion && e.mask && start.elapsed().as_millis() < 120 {
                fx.opacity = (start.elapsed().as_millis() * 255 / 120) as u8;
                transient = true;
            }
            if fx.dragging && motion && e.dashes {
                fx.phase = phase;
                steady = Some(30.0);
            }
        } else if let Some((_, r)) = self.feedback.selected.take() {
            if self.jobs.pending.is_none()
                && self.jobs.photos.is_empty()
                && self.bar.panel == Panel::None
                && !self.bar.moving_nav
            {
                self.feedback.leaving = Some((Instant::now(), r));
            }
        }
        if motion && e.mask {
            if let Some((at, r)) = self.feedback.leaving {
                let ms = at.elapsed().as_millis();
                if ms < 180 {
                    fx.fade = Some((r, ((180 - ms) * 255 / 180) as u8));
                    transient = true;
                }
            }
        }
        if motion {
            if let Some((r, at)) = self.feedback.shot {
                let ms = at.elapsed().as_millis();
                if ms < 240 && (e.region_flash || p.flash) {
                    let full = crate::platform::overlay::is_full_monitor(r);
                    let alpha = if e.region_flash && !full {
                        (180u128.saturating_sub(ms) * 255 * e.brightness as u128 / 18000) as u8
                    } else {
                        0
                    };
                    let edge = if p.flash {
                        ((240 - ms) * 255 / 240) as u8
                    } else {
                        0
                    };
                    fx.flash = Some((r, alpha, edge));
                    transient = true;
                }
            }
        }
        if e.border {
            if let Some(v) = &self.jobs.video {
                let s = v.control.snapshot();
                let r = Region {
                    w: v.area.w & !1,
                    h: v.area.h & !1,
                    ..v.area
                };
                if !s.stopped {
                    let secs = s.elapsed.as_secs();
                    let _ = secs;
                    let (color, offset) = if !v.control.ready() {
                        (native::MASK_EDGE, Some(0))
                    } else if s.paused {
                        (native::PAUSE, Some(0))
                    } else {
                        let shift = if motion && e.march {
                            steady = Some(30.0);
                            phase
                        } else {
                            0
                        };
                        (native::REC, Some(shift))
                    };
                    fx.recording = Some((r, color, String::new(), offset));
                }
            } else if let Some((_, r, _, _)) = self.jobs.pending.as_ref() {
                let shift = if motion && e.count {
                    steady = Some(30.0);
                    phase
                } else {
                    0
                };
                fx.recording = Some((*r, native::PAUSE, String::new(), Some(shift)));
            } else if let Some((r, at)) = self.feedback.saved {
                let ms = at.elapsed().as_millis();
                if ms < 500 && !select {
                    let color = saved_color(ms, motion);
                    fx.recording = Some((r, color, String::new(), None));
                    transient = true;
                }
            }
        }
        self.overlay.effects(fx);
        if transient {
            crate::ui::repaint::now(ctx);
        } else if let Some(fps) = steady {
            crate::ui::repaint::rate(ctx, fps);
        }
    }
}
#[test]
fn snap_has_release_margin() {
    let mut f = Feedback {
        edges: vec![Region {
            x: -100,
            y: 0,
            w: 100,
            h: 200,
        }],
        ..Default::default()
    };
    assert_eq!(f.snap_point((-95, 20), 1.), (-100, 20));
    assert_eq!(f.snap_point((-91, 20), 1.), (-100, 20));
    assert_eq!(f.snap_point((-89, 20), 1.), (-89, 20));
}

#[test]
fn stop_motion_clears_transient_animation_state() {
    let now = Instant::now();
    let region = Region {
        x: 1,
        y: 2,
        w: 30,
        h: 40,
    };
    let mut f = Feedback {
        selected: Some((now, None)),
        leaving: Some((now, Some(region))),
        shot: Some((region, now)),
        saved: Some((region, now)),
        tick: Some(2),
        edges: vec![region],
        ..Default::default()
    };
    f.stop_motion();
    assert!(f.selected.is_none());
    assert!(f.leaving.is_none());
    assert!(f.shot.is_none());
    assert!(f.saved.is_none());
    assert!(f.tick.is_none());
    assert_eq!(f.edges, vec![region]);
}

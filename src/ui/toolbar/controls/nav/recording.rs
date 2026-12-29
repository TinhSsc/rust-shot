use super::super::super::motion;
use super::super::super::*;
use super::{Nav, NavLayout};

impl Nav<'_> {
    pub(crate) fn recording(&mut self, a: &mut State) -> Option<Command> {
        self.layout = NavLayout::new(self.r.width(), a.narrow);
        let stopped = a.status.is_none_or(|s| s.stopped);
        let mut cmd = self.recording_status(a, stopped);
        if stopped || self.r.width() < 396. {
            cmd = self.recording_controls(a, stopped).or(cmd);
        }
        self.fold(a);
        cmd
    }

    fn recording_status(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
        let key = if a.failed_video.is_some() {
            if a.recovering {
                2
            } else {
                1
            }
        } else if stopped {
            3
        } else {
            0
        };
        let alpha = motion::enter(
            self.ui.ctx(),
            Id::new("nav.status"),
            key,
            self.reduce || self.moving,
        );
        let r = self.r;
        let p = self.p;
        let reduce = self.reduce;
        let motion_reduced = self.motion_reduced;
        let static_buttons = self.static_buttons;
        let static_icons = self.static_icons;
        let moving = self.moving;
        let layout = self.layout;
        let mut child = self.ui.new_child(UiBuilder::new().max_rect(r));
        child.set_opacity(alpha.max(0.001));
        let mut nav = Nav {
            ui: &mut child,
            r,
            p,
            reduce,
            motion_reduced,
            static_buttons,
            static_icons,
            moving,
            layout,
        };
        nav.recording_status_inner(a, stopped)
    }

    fn recording_status_inner(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
        if a.failed_video.is_some() {
            self.recording_failed(a)
        } else if stopped {
            self.recording_saving(a);
            None
        } else {
            self.recording_active(a)
        }
    }

    fn recording_failed(&mut self, a: &mut State) -> Option<Command> {
        let p = self.p;
        let mut cmd = None;
        let instant_icons = self.static_icons || self.moving || self.reduce;
        Icon::Warning.paint_reveal_once(
            self.ui,
            eframe::egui::Id::new("nav.rec.failed.warn"),
            self.at(26.),
            p.warning,
            20.,
            instant_icons,
        );
        self.text(78., a.prefs.lang.text().save_failed, 14., p.text);
        if a.recovering {
            self.spinner(145., 1.);
        } else if self.tool(
            "recover",
            145.,
            Icon::Reset,
            a.prefs.lang.text().try_saving_another_file,
            false,
            true,
            1.,
        ) {
            cmd = Some(Command::RecoverVideo);
        }
        cmd
    }

    fn recording_saving(&mut self, a: &mut State) {
        let t = a.prefs.lang.text();
        let p = self.p;
        self.spinner(26., 1.);
        let label = match a.saving_progress {
            Some((saved, total)) if total > 1 => format!("{} · {saved}/{total}", t.flow_export),
            _ => t.saving.to_owned(),
        };
        self.text(104., &label, 14., p.text);
    }

    fn recording_active(&mut self, a: &mut State) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        let s = a.status.unwrap();
        let secs = s.elapsed.as_secs();
        if s.paused {
            Icon::Pause.paint_reveal_once(
                self.ui,
                eframe::egui::Id::new("nav.rec.paused.icon"),
                self.at(24.),
                p.pause,
                17.,
                self.static_icons || self.moving || self.reduce,
            );
        } else {
            self.ui
                .ctx()
                .data_mut(|d| d.remove::<f64>(eframe::egui::Id::new("nav.rec.paused.icon")));
            let dot = if a.prefs.effects.pulse && !self.motion_reduced {
                crate::ui::repaint::rate(self.ui.ctx(), 25.0);
                let now = self.ui.input(|i| i.time) as f32;
                let phase = (now.rem_euclid(motion::PULSE_PERIOD) / motion::PULSE_PERIOD)
                    * std::f32::consts::TAU;
                self.red().gamma_multiply(0.83 + 0.17 * phase.cos())
            } else {
                self.red()
            };
            self.ui.painter().circle_filled(self.at(24.), 6., dot);
        }
        self.text(
            65.,
            &format!("{:02}:{:02}", secs / 60, secs % 60),
            15.,
            p.text,
        );
        let (icon, tip) = if s.paused {
            (Icon::Play, t.resume)
        } else {
            (Icon::Pause, t.pause)
        };
        if self.r.width() >= 396. {
            return self.live_strip(a, tip);
        }
        if self.tool("pause_resume", 111., icon, tip, false, true, 1.) {
            cmd = Some(Command::Toggle);
        }
        let stop = self.slot(147., 32.);
        let hit = self.button_visual(
            "stop", stop, stop, t.stop, true, false, p.stop_bg, p.stop_bg, 12, 1.,
        );
        if hit.clicked {
            cmd = Some(Command::Stop);
        }
        let instant_icons = self.static_icons || self.moving || self.reduce;
        Icon::Stop.paint_motion(
            self.ui,
            eframe::egui::Id::new("nav.rec.stop.icon"),
            self.at(147.),
            self.red(),
            22.,
            hit.hovered,
            hit.clicked,
            0.,
            instant_icons,
        );
        cmd
    }

    fn live_strip(&mut self, a: &mut State, pause: &str) -> Option<Command> {
        let t = a.prefs.lang.text();
        let mic = a.session_mic.unwrap_or(a.prefs.video.mic);
        let sound = a.session_system.unwrap_or(a.prefs.video.system_audio);
        self.line(94., 1.);
        if self.tool("live-mic", 112., Icon::Mic, t.microphone, mic, true, 1.) {
            a.session_mic = Some(!mic);
        }
        if self.tool(
            "live-system",
            145.,
            Icon::Volume,
            t.system_audio,
            sound,
            true,
            1.,
        ) {
            a.session_system = Some(!sound);
        }
        let toggle = self.slot(203., 82.);
        let hit = self.button_visual(
            "pause_resume",
            toggle,
            toggle,
            pause,
            true,
            false,
            self.p.tab_active,
            self.p.tab_active,
            16,
            1.,
        );
        self.text(203., pause, 13., hit.fg);
        if hit.clicked {
            return Some(Command::Toggle);
        }
        let stop = self.slot(272., 52.);
        let hit = self.button_visual(
            "stop",
            stop,
            stop,
            t.stop,
            true,
            false,
            self.red(),
            self.red(),
            16,
            1.,
        );
        self.text(272., t.flow_stop, 13., self.p.on_accent);
        if hit.clicked {
            return Some(Command::Stop);
        }
        if a.processing {
            self.spinner(314., 1.);
        } else if self.tool("snap", 314., Icon::Camera, t.snap, false, true, 1.) {
            return Some(Command::Snapshot);
        }
        if self.tool(
            "scope",
            347.,
            Icon::Maximize,
            t.scope_region,
            a.selecting,
            true,
            1.,
        ) {
            if a.selecting {
                a.restore_video();
            } else {
                return Some(Command::Reset);
            }
        }
        None
    }

    fn recording_controls(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        let snap_alpha = self.layout.alpha(211.);
        if snap_alpha > 0.01 {
            self.line(171., snap_alpha);
            if a.processing {
                self.ui.painter().rect_filled(
                    self.slot(195., 32.),
                    12,
                    p.tab_active.gamma_multiply(snap_alpha),
                );
                self.spinner(195., snap_alpha);
            } else if self.tool("snap", 195., Icon::Camera, t.snap, false, true, snap_alpha) {
                cmd = Some(Command::Snapshot);
            }
        }
        let scope_alpha = self.layout.alpha(247.);
        if scope_alpha > 0.01
            && self.tool(
                "scope",
                231.,
                Icon::Maximize,
                t.scope_region,
                a.selecting,
                true,
                scope_alpha,
            )
        {
            if a.selecting {
                a.restore_video();
            } else {
                cmd = Some(Command::Reset);
            }
        }
        let mic_alpha = self.layout.alpha(283.);
        if mic_alpha > 0.01
            && self.tool(
                "mic",
                267.,
                Icon::Mic,
                a.prefs.lang.text().audio,
                a.panel == Panel::Audio,
                !stopped,
                mic_alpha,
            )
        {
            a.panel(Panel::Audio);
        }
        let utilities_alpha = self.layout.alpha(343.);
        if utilities_alpha > 0.01 {
            self.utilities(a, 303. + (self.r.width() - 398.).max(0.), utilities_alpha);
        }
        cmd
    }
}

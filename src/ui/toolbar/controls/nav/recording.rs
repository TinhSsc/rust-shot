use super::super::super::*;
use super::audio::AudioSpec;
use super::base::ButtonSpec;
use super::model::{mic_icon, mic_tip, scope_tip, shortcut_suffix, system_tip, NavTone};
use super::Nav;
use super::NavLayout;

impl Nav<'_> {
    pub(crate) fn recording(&mut self, a: &mut State) -> Option<Command> {
        self.row = 1;
        self.layout = NavLayout::new(self.r.width(), a.narrow);
        let stopped = a.status.is_none_or(|s| s.stopped);
        // Strip rộng theo hysteresis: đổi bố cục một lần gần width chốt,
        // không bật/tắt liên tục khi width dao động quanh 396.
        let wide = a.strip_wide(Strip::Live, self.r.width());
        let mut cmd = self.recording_status(a, stopped, wide);
        if stopped || !wide {
            cmd = self.recording_controls(a, stopped).or(cmd);
        }
        self.fold(a);
        cmd
    }

    fn recording_status(&mut self, a: &mut State, stopped: bool, wide: bool) -> Option<Command> {
        if a.failed_video.is_some() {
            self.recording_failed(a)
        } else if stopped {
            self.recording_saving(a);
            None
        } else {
            self.recording_active(a, wide)
        }
    }

    fn recording_failed(&mut self, a: &mut State) -> Option<Command> {
        let p = self.p;
        let t = a.prefs.lang.text();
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
        self.text(78., t.save_failed, 14., p.text);
        if a.recovering {
            self.spinner(145., 1.);
        } else if self.tool(
            "recover",
            145.,
            Icon::Reset,
            t.try_saving_another_file,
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
        let exporting = a
            .status
            .is_some_and(|s| s.stage == crate::core::clock::Stage::Exporting);
        let label = match (exporting, a.saving_progress) {
            (_, Some((saved, total))) if total > 1 => {
                format!("{} · {saved}/{total}", t.flow_export)
            }
            (true, _) => t.flow_export.to_owned(),
            _ => t.saving.to_owned(),
        };
        self.text(104., &label, 14., p.text);
    }

    fn recording_active(&mut self, a: &mut State, wide: bool) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        let s = a.status.unwrap();
        let secs = s.elapsed.as_secs();
        if s.paused {
            Icon::Pause.paint_reveal_once(
                self.ui,
                eframe::egui::Id::new(("nav.rec.paused.icon", self.row)),
                self.at(24.),
                p.pause,
                17.,
                self.static_icons || self.moving || self.reduce,
            );
        } else {
            self.ui.ctx().data_mut(|d| {
                d.remove::<f64>(eframe::egui::Id::new(("nav.rec.paused.icon", self.row)))
            });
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
        let (icon, pause_label) = if s.paused {
            (Icon::Play, t.resume)
        } else {
            (Icon::Pause, t.pause)
        };
        let tip = format!(
            "{pause_label}{}",
            shortcut_suffix(a, crate::core::shortcuts::Id::Pause)
        );
        if wide {
            return self.live_strip(a, pause_label, &tip);
        }
        let x = self.layout.narrow_pause_x();
        if self.tool("pause_resume", x, icon, &tip, false, true, 1.) {
            cmd = Some(Command::Toggle);
        }
        let stop_x = self.layout.narrow_stop_x();
        let stop = self.slot(stop_x, 32.);
        let stop_tip = format!(
            "{}{}",
            t.stop,
            shortcut_suffix(a, crate::core::shortcuts::Id::Stop)
        );
        let hit = self.button(ButtonSpec {
            key: "stop",
            rect: stop,
            bg_rect: stop,
            tip: &stop_tip,
            enabled: true,
            selected: false,
            loading: false,
            error: false,
            tone: NavTone::Danger,
            radius: theme::CONTROL_RADIUS,
            alpha: 1.,
        });
        if hit.clicked {
            cmd = Some(Command::Stop);
        }
        let instant_icons = self.static_icons || self.moving || self.reduce;
        Icon::Stop.paint_motion(
            self.ui,
            eframe::egui::Id::new(("nav.rec.stop.icon", self.row)),
            self.at(stop_x),
            hit.icon,
            22.,
            hit.hovered,
            hit.clicked,
            0.,
            instant_icons,
        );
        cmd
    }

    fn live_strip(&mut self, a: &mut State, pause: &str, pause_tip: &str) -> Option<Command> {
        let t = a.prefs.lang.text();
        self.line(94., 1.);
        self.live_audio(a, t);
        let mut cmd = self.live_transport(a, t, pause, pause_tip);
        let snap_x = self.layout.live_snap_x();
        if a.processing {
            self.spinner(snap_x, 1.);
        } else if self.tool_sized(
            "snap",
            snap_x,
            32.,
            Icon::Camera,
            t.snap,
            false,
            true,
            1.,
            0.,
        ) && cmd.is_none()
        {
            cmd = Some(Command::Snapshot);
        }
        let scope_x = self.layout.live_scope_x();
        let scope_tip = scope_tip(a, t);
        if self.tool_sized(
            "scope",
            scope_x,
            26.,
            Icon::Maximize,
            &scope_tip,
            a.selecting,
            true,
            1.,
            0.,
        ) {
            if a.selecting {
                a.restore_video();
            } else if cmd.is_none() {
                cmd = Some(Command::Reset);
            }
        }
        cmd
    }

    fn live_audio(&mut self, a: &mut State, t: &crate::i18n::Text) {
        let mic = a.session_mic.unwrap_or(a.prefs.video.mic);
        let sound = a.session_system.unwrap_or(a.prefs.video.system_audio);
        let mic_tip = mic_tip(
            t,
            mic,
            !a.mic_missing,
            a.mic_error,
            a.mic_error_reason.as_deref(),
        );
        let mic_x = self.layout.live_mic_x();
        if self.audio_toggle(
            a,
            AudioSpec {
                key: "live-mic",
                x: mic_x,
                width: 32.,
                on: mic,
                available: !a.mic_missing,
                error: a.mic_error,
                mic: true,
                tip: &mic_tip,
                alpha: 1.,
                level: a.audio_level_mic,
            },
        ) {
            if a.mic_error {
                a.panel(Panel::Audio);
            } else {
                a.session_mic = Some(!mic);
            }
        }
        let sys_tip = system_tip(
            t,
            sound,
            !a.system_missing,
            a.system_error,
            a.system_error_reason.as_deref(),
        );
        let sys_x = self.layout.live_system_x();
        if self.audio_toggle(
            a,
            AudioSpec {
                key: "live-system",
                x: sys_x,
                width: 32.,
                on: sound,
                available: !a.system_missing,
                error: a.system_error,
                mic: false,
                tip: &sys_tip,
                alpha: 1.,
                level: 0.,
            },
        ) {
            if a.system_error {
                a.panel(Panel::Audio);
            } else {
                a.session_system = Some(!sound);
            }
        }
    }

    fn live_transport(
        &mut self,
        a: &State,
        t: &crate::i18n::Text,
        pause: &str,
        pause_tip: &str,
    ) -> Option<Command> {
        let mut cmd = None;
        let px = self.layout.live_pause_x();
        let toggle = self.slot(px, 82.);
        let hit = self.button(ButtonSpec {
            key: "pause_resume",
            rect: toggle,
            bg_rect: toggle,
            tip: pause_tip,
            enabled: true,
            selected: true,
            loading: false,
            error: false,
            tone: NavTone::Neutral,
            radius: theme::BUTTON_RADIUS,
            alpha: 1.,
        });
        self.text(px, pause, 13., hit.fg);
        if hit.clicked {
            cmd = Some(Command::Toggle);
        }
        let sx = self.layout.live_stop_x();
        let stop = self.slot(sx, 52.);
        let stop_tip = format!(
            "{}{}",
            t.stop,
            shortcut_suffix(a, crate::core::shortcuts::Id::Stop)
        );
        let hit = self.button(ButtonSpec {
            key: "stop",
            rect: stop,
            bg_rect: stop,
            tip: &stop_tip,
            enabled: true,
            selected: true,
            loading: false,
            error: false,
            tone: NavTone::Danger,
            radius: theme::BUTTON_RADIUS,
            alpha: 1.,
        });
        self.text(sx, t.flow_stop, 13., hit.fg);
        if hit.clicked && cmd.is_none() {
            cmd = Some(Command::Stop);
        }
        cmd
    }

    fn recording_controls(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        let snap_alpha = self.layout.alpha(211.);
        let snap_x = self.layout.recording_snap_x();
        if snap_alpha > 0.01 {
            self.line(171., snap_alpha);
            if a.processing {
                self.ui.painter().rect_filled(
                    self.slot(snap_x, 32.),
                    12,
                    p.tab_active.gamma_multiply(snap_alpha),
                );
                self.spinner(snap_x, snap_alpha);
            } else if self.tool_sized(
                "snap",
                snap_x,
                32.,
                Icon::Camera,
                t.snap,
                false,
                true,
                snap_alpha,
                0.,
            ) {
                cmd = Some(Command::Snapshot);
            }
        }
        let scope_alpha = self.layout.alpha(247.);
        let scope_x = self.layout.recording_scope_x();
        if scope_alpha > 0.01 {
            let scope_tip = scope_tip(a, t);
            if self.tool_sized(
                "scope",
                scope_x,
                32.,
                Icon::Maximize,
                &scope_tip,
                a.selecting,
                true,
                scope_alpha,
                0.,
            ) {
                if a.selecting {
                    a.restore_video();
                } else {
                    cmd = Some(Command::Reset);
                }
            }
        }
        let mic_alpha = self.layout.alpha(283.);
        let mic_x = self.layout.recording_mic_x();
        if mic_alpha > 0.01 {
            let mic_on = a.session_mic.unwrap_or(a.prefs.video.mic);
            let icon = mic_icon(mic_on, !a.mic_missing, a.mic_error);
            if self.tool(
                "mic",
                mic_x,
                icon,
                t.audio,
                a.panel == Panel::Audio,
                !stopped,
                mic_alpha,
            ) {
                a.panel(Panel::Audio);
            }
        }
        let utilities_alpha = self.layout.alpha(343.);
        if utilities_alpha > 0.01 {
            self.utilities(a, self.layout.recording_utilities_x(), utilities_alpha);
        }
        cmd
    }
}

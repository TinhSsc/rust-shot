use super::super::super::*;
use super::Nav;

impl Nav<'_> {
    pub(crate) fn recording(&mut self, a: &mut State) -> Option<Command> {
        let stopped = a.status.is_none_or(|s| s.stopped);
        let mut cmd = self.recording_status(a, stopped);
        cmd = self.recording_controls(a, stopped).or(cmd);
        self.ui.set_opacity(self.opacity);
        self.fold(a);
        cmd
    }

    fn recording_status(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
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
        Icon::Warning.paint(self.ui, self.at(26.), p.warning, 20.);
        self.text(78., a.prefs.tr("Lỗi lưu", "Save failed"), 14., p.text);
        if a.recovering {
            self.spinner(145.);
        } else if self.tool(
            145.,
            Icon::Reset,
            a.prefs
                .tr("Thử lưu sang tệp mới", "Try saving to another file"),
            false,
            true,
        ) {
            cmd = Some(Command::RecoverVideo);
        }
        cmd
    }

    fn recording_saving(&mut self, a: &mut State) {
        let t = a.prefs.lang.text();
        let p = self.p;
        self.spinner(26.);
        let label = match a.saving_progress {
            Some((saved, total)) if total > 1 => format!("{} · {saved}/{total}", t.saving),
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
            Icon::Pause.paint(self.ui, self.at(24.), p.pause, 17.);
        } else {
            self.ui.painter().circle_filled(
                self.at(24.),
                6.,
                if a.prefs.effects.pulse && !a.prefs.reduce_motion {
                    self.ui
                        .ctx()
                        .request_repaint_after(std::time::Duration::from_millis(40));
                    self.red().gamma_multiply(
                        0.83 + 0.17 * (s.elapsed.as_secs_f32() * std::f32::consts::TAU / 1.6).cos(),
                    )
                } else {
                    self.red()
                },
            );
        }
        self.text(
            65.,
            &format!("{:02}:{:02}", secs / 60, secs % 60),
            if secs < 6000 { 17. } else { 13. },
            p.text,
        );
        let (icon, tip) = if s.paused {
            (Icon::Play, t.resume)
        } else {
            (Icon::Pause, t.pause)
        };
        if self.tool(111., icon, tip, false, true) {
            cmd = Some(Command::Toggle);
        }
        let stop = self.slot(147., 32.);
        self.ui.painter().rect_filled(stop, 12, p.stop_bg);
        if self.button("stop", stop, t.stop) {
            cmd = Some(Command::Stop);
        }
        Icon::Stop.paint(self.ui, self.at(147.), self.red(), 22.);
        cmd
    }

    fn recording_controls(&mut self, a: &mut State, stopped: bool) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        if self.reveal(211.) {
            self.line(171.);
            if a.processing {
                self.ui
                    .painter()
                    .rect_filled(self.slot(195., 32.), 12, p.tab_active);
                self.spinner(195.);
            } else if self.tool(195., Icon::Camera, t.snap, false, true) {
                cmd = Some(Command::Snapshot);
            }
        }
        if self.reveal(247.) && self.tool(231., Icon::Maximize, t.scope_region, a.selecting, true) {
            if a.selecting {
                a.restore_video();
            } else {
                cmd = Some(Command::Reset);
            }
        }
        if self.reveal(283.)
            && self.tool(
                267.,
                Icon::Mic,
                a.prefs.tr("Âm thanh", "Audio"),
                a.panel == Panel::Audio,
                !stopped,
            )
        {
            a.panel(Panel::Audio);
        }
        if self.reveal(343.) {
            self.utilities(a, 303. + (self.r.width() - 398.).max(0.));
        }
        cmd
    }
}

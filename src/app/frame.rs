use super::*;
use crate::ui::toolbar::{self, Panel};
use eframe::egui;
use shell::Action;
use std::time::{Duration, Instant};
impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.jobs.busy() {
                return;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.event(Action::Quit);
        }
        let shortcuts_open = self.bar.panel == Panel::Settings && self.bar.group == 5;
        let capturing = shortcuts_open && self.bar.sc.capture.is_some();
        while let Ok(a) = self.shell.rx.try_recv() {
            if capturing && matches!(a, Action::Key(_)) {
                continue;
            }
            self.event(a)
        }
        if self.quitting && !self.jobs.busy() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.tick_update(ctx);
        self.take_launch();
        if self.hidden && !self.temp_open && self.jobs.pending.is_none() {
            self.bar
                .tick_notices(Instant::now(), self.bar.prefs.seconds, true);
            self.shell.bus.hide();
            return;
        }
        self.tick_focus(ctx);
        if let Some((_, _, until, _)) = self.jobs.pending.as_ref() {
            let left = until.saturating_duration_since(Instant::now());
            self.bar.countdown = Some(left.as_millis().div_ceil(1000) as u64);
            if left.is_zero() {
                self.bar.countdown = None;
                let (mode, r, _, prefs) = self.jobs.pending.take().unwrap();
                self.start(mode, r, prefs);
            }
        }
        if self.hidden && self.jobs.pending.is_some() {
            self.jobs.pending = None;
            self.bar.countdown = None;
        }
        self.bar.status = self.jobs.status();
        self.bar.saving_progress = self.jobs.saving_progress();
        self.bar.source = self
            .jobs
            .video
            .as_ref()
            .map(|v| v.area)
            .or_else(|| self.bar.failed_video.as_ref().and(self.bar.source));
        self.bar.processing = !self.jobs.photos.is_empty();
        self.bar.dragging = self.anchor.is_some();
        if !shortcuts_open {
            self.bar.sc.capture = None;
            self.bar.sc.popover = None;
            self.bar.sc.confirm_all = false;
            self.bar.sc.retry_id = None;
        }
        if shortcuts_open && self.bar.sc.capture.is_some() {
            crate::features::shortcuts::adapter::poll(&mut self.bar, ctx);
            ctx.request_repaint();
        } else if !self.hidden {
            self.keys(ctx);
        }
        self.feedback_tick();
        let status = self.jobs.status();
        let state = status.map(|s| (s.paused, s.stopped));
        if state != self.last_status {
            self.last_status = state;
            self.shell.sync(self.bar.prefs.lang.text(), status);
        }
        self.bar.status = status;
        self.bar.processing = !self.jobs.photos.is_empty();
        self.bar.source = self
            .jobs
            .video
            .as_ref()
            .map(|v| v.area)
            .or_else(|| self.bar.failed_video.as_ref().and(self.bar.source));
        if !self.overlay.excluded && self.jobs.video.is_some()
            || self.hidden && self.bar.notices.is_empty()
        {
            self.shell.bus.hide();
            return;
        }
        if self.jobs.busy() || !self.bar.notices.is_empty() || self.jobs.pending.is_some() {
            ctx.request_repaint_after(Duration::from_millis(90));
        }
        ctx.set_theme(match self.bar.prefs.theme {
            1 => egui::ThemePreference::Light,
            2 => egui::ThemePreference::Dark,
            _ => egui::ThemePreference::System,
        });
        let notices_enabled = self.bar.prefs.notices;
        self.bar
            .tick_notices(Instant::now(), self.bar.prefs.seconds, self.hidden);
        if self.bar.notices.len() > 8 {
            self.bar.trim_notices(notices_enabled);
        }
        if self.hidden && self.bar.notices.is_empty() {
            self.hide();
            return;
        }
        let scale = ctx.pixels_per_point();
        if self
            .bar
            .selection
            .is_some_and(|r| r.intersection(self.overlay.screen) != Some(r))
        {
            self.anchor = None;
            self.bar.selection = None;
        }

        if !self.bar.moving_nav
            && self.bar.selecting
            && self.bar.panel == Panel::None
            && !self.bar.folded
        {
            self.drag(scale);
            self.bar.processing = !self.jobs.photos.is_empty();
        }
        self.bar.dragging = self.anchor.is_some();
        let (now, interacting) = ctx.input(|i| {
            (
                i.time,
                i.pointer.hover_pos().is_some()
                    || i.pointer.any_down()
                    || i.events
                        .iter()
                        .any(|e| matches!(e, egui::Event::Key { .. })),
            )
        });
        if self.bar.moving_nav {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
            self.bar.moving_nav = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0;
            self.bar.idle_since = None;
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        self.bar.update_fold(now, interacting);
        let before = (
            self.bar.panel,
            self.bar.mode,
            self.bar.folded,
            self.bar.selecting,
            self.bar.notices.len(),
        );
        let (nav, panel) = self.layout(ctx, scale);
        if let Some(cmd) = toolbar::render(&mut self.bar, ctx, nav, panel) {
            self.execute(cmd);
            ctx.request_repaint();
        }
        if before
            != (
                self.bar.panel,
                self.bar.mode,
                self.bar.folded,
                self.bar.selecting,
                self.bar.notices.len(),
            )
        {
            ctx.request_repaint();
        }
        if self.bar.moving_nav {
            self.tips.dismiss();
            self.layout(ctx, scale);
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        self.tips.sync(
            ctx,
            !self.bar.prefs.reduced_motion() && self.bar.prefs.effects.tips,
            self.bar.moving_nav,
        );
        if !self.bar.prefs.remember_area {
            self.bar.prefs.area = None;
        } else if self.anchor.is_none()
            && (self.bar.source.is_some() || self.bar.selection.is_some())
        {
            self.bar.prefs.area = self
                .bar
                .source
                .or(self.bar.selection)
                .filter(|_| self.bar.prefs.remember_area);
        }
        if crate::features::shortcuts::adapter::tick(&mut self.bar) {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        if self.preferences() {
            ctx.request_repaint();
        }
    }
}

fn focus_lost(previous: Option<bool>, current: Option<bool>) -> bool {
    previous == Some(true) && current == Some(false)
}

impl App {
    fn tick_focus(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused);
        if focus_lost(self.focused, focused)
            && self.jobs.video.is_none()
            && self.jobs.pending.is_none()
            && self.bar.failed_video.is_none()
            && self.jobs.photos.is_empty()
        {
            self.bar.clear_selection(false);
            self.anchor = None;
        }
        self.focused = focused;
    }

    fn update_busy(&self) -> bool {
        self.jobs.video.is_some()
            || !self.jobs.photos.is_empty()
            || self.jobs.pending.is_some()
            || self.jobs.file_ops > 0
            || self.bar.export.checking
            || self.bar.export.previewing
    }

    pub(super) fn install_update(&mut self) {
        if !self.bar.update.queue_install(self.update_busy()) {
            return;
        }
        self.open_update_feed();
    }

    fn open_update_feed(&mut self) {
        let url = self.bar.update.feed_url();
        let ok = crate::platform::open::uri(url);
        self.bar.update.note_install_failed(!ok);
    }

    fn tick_update(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let busy = self.update_busy();
        if self.bar.update.take_pending_install(busy) {
            self.open_update_feed();
        }
        if self.bar.update.pending_install {
            ctx.request_repaint_after(Duration::from_secs(5));
        }
        if !self.bar.update.due(now) {
            if let Some(due) = self.bar.update.next_due {
                ctx.request_repaint_after(due.saturating_duration_since(now));
            }
            return;
        }
        if busy {
            ctx.request_repaint_after(Duration::from_secs(5));
            return;
        }
        let (Some(pkg), Some(channel)) =
            (self.bar.update.installed.clone(), self.bar.update.channel)
        else {
            return;
        };
        self.bar.update.begin_check();
        let bus = self.shell.bus.clone();
        std::thread::spawn(move || {
            let result = crate::features::update::check(&pkg, channel);
            bus.send(shell::Action::UpdateChecked(result));
        });
    }

    fn take_launch(&mut self) {
        if let Some(mode) = self.launch.take() {
            if let Some(r) = self.bar.prefs.area.filter(|r| {
                r.intersection(self.overlay.screen) == Some(*r) && self.bar.prefs.remember_area
            }) {
                self.bar.mode = mode;
                self.request(r);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_loss_only_on_focused_to_unfocused_transition() {
        assert!(focus_lost(Some(true), Some(false)));
        assert!(!focus_lost(None, Some(false)));
        assert!(!focus_lost(Some(true), Some(true)));
        assert!(!focus_lost(Some(false), Some(true)));
    }
}

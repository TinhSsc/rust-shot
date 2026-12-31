use super::*;
use crate::core::update::Distribution;
use crate::ui::toolbar::{self, Panel};
use eframe::egui;
use shell::Action;
use std::time::{Duration, Instant};
impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        crate::ui::repaint::begin(ctx);
        let was_moving = self.sync_nav_drag(ctx);
        self.shell
            .bus
            .dragging
            .store(self.bar.moving_nav, std::sync::atomic::Ordering::Relaxed);
        let timed_out = self
            .quit_since
            .is_some_and(|at| at.elapsed() >= Duration::from_secs(5));
        let quit_ready = self.quitting && (!self.jobs.busy() || timed_out);
        if ctx.input(|i| i.viewport().close_requested()) {
            let confirming = self.bar.panel == Panel::Quit || self.bar.confirm_open();
            match lifecycle::close_reply_after_confirm(
                self.quitting,
                self.jobs.busy(),
                confirming,
                timed_out,
            ) {
                lifecycle::CloseReply::Allow => return,
                lifecycle::CloseReply::Wait => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                lifecycle::CloseReply::Handle => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.window_action(lifecycle::WindowAction::RequestClose);
                }
            }
        }
        let shortcuts_open = self.bar.panel == Panel::ShortcutSetup
            || (self.bar.panel == Panel::Settings
                && self.bar.group == crate::ui::toolbar::SHORTCUTS_GROUP);
        let capturing = shortcuts_open && self.bar.sc.capture.is_some();
        let mut seen_keys = std::collections::HashSet::new();
        while let Ok(a) = self.shell.rx.try_recv() {
            if capturing && matches!(a, Action::Key(_)) {
                continue;
            }
            if let Action::Key(id) = a {
                if !seen_keys.insert(id) {
                    continue;
                }
            }
            self.event(a)
        }
        if quit_ready {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.minimized = self.shell.bus.is_minimized();
        self.sync_window();
        self.sync_tray();
        if self.minimized {
            self.bar
                .tick_notices(Instant::now(), self.bar.prefs.seconds, true);
            self.stop_hidden_motion(ctx);
            return;
        }
        self.tick_ffmpeg(ctx);
        self.tick_update(ctx);
        self.take_launch();
        if self.hidden_early_exit(ctx) {
            return;
        }
        self.tick_focus(ctx);
        self.tick_pending(ctx);
        let status = self.jobs.status();
        self.bar.status = status;
        self.bar.saving_progress = self.jobs.saving_progress();
        self.bar.source = self
            .jobs
            .video
            .as_ref()
            .map(|v| v.area)
            .or_else(|| self.bar.failed_video.as_ref().and(self.bar.source));
        self.sync_processing(ctx);
        self.bar.dragging = self.anchor.is_some();
        if !shortcuts_open {
            self.bar.sc.capture = None;
            self.bar.sc.popover = None;
            self.bar.sc.confirm_all = false;
            self.bar.sc.retry_id = None;
        }
        include!("frame_update_1_body.rsinc");
        if crate::features::shortcuts::adapter::tick(&mut self.bar) {
            crate::ui::repaint::after(ctx, Duration::from_millis(80));
        }
        if self.preferences() {
            crate::ui::repaint::now(ctx);
        }
        crate::ui::repaint::flush(ctx, true);
    }
}

fn focus_lost(previous: Option<bool>, current: Option<bool>) -> bool {
    previous == Some(true) && current == Some(false)
}

fn countdown_delay(left: Duration) -> Duration {
    let ms = left.as_millis() as u64;
    let secs = ms.div_ceil(1000).max(1);
    Duration::from_millis(ms.saturating_sub((secs - 1) * 1000).max(1))
}

include!("frame.rsinc");

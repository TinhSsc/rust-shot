use super::*;
use crate::core::update::Distribution;
use crate::ui::toolbar::{self, Panel};
use eframe::egui;
use shell::Action;
use std::time::{Duration, Instant};
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.update_impl(ctx, frame);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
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

impl App {
    fn sync_tray(&mut self) {
        let status = self.jobs.status();
        let visibility =
            lifecycle::resolve_visibility(self.hidden, self.tray_hidden, self.temp_open);
        let activity = self.activity();
        let tray_status = lifecycle::tray_status(visibility, activity, self.needs_attention());
        let icon = lifecycle::icon_state(visibility, self.minimized, activity);
        let tray_key = (
            status.map(|s| (s.paused, s.stopped)),
            tray_status,
            icon,
            self.can_restore_ui(),
            self.hidden,
            self.bar.prefs.lang,
        );
        if self.last_status != Some(tray_key) {
            self.last_status = Some(tray_key);
            self.shell.sync(
                self.bar.prefs.lang,
                status,
                tray_status,
                icon,
                self.can_restore_ui(),
                self.hidden,
            );
        }
    }
    fn sync_window(&mut self) {
        if !self.hidden && !self.window_visible && !self.capture_ui_hidden {
            self.window_visible = self.shell.bus.show_no_activate();
        }
    }
    fn sync_processing(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.bar.sync_processing(!self.jobs.photos.is_empty(), now);
        if let Some(delay) = self.bar.photo_loading_delay(now) {
            crate::ui::repaint::after(ctx, delay);
        }
    }
    fn tick_pending(&mut self, ctx: &egui::Context) {
        if let Some((_, _, until, _)) = self.jobs.pending.as_ref() {
            let left = until.saturating_duration_since(Instant::now());
            self.bar.countdown = Some(left.as_millis().div_ceil(1000) as u64);
            if left.is_zero() {
                self.bar.countdown = None;
                let (mode, r, _, prefs) = self.jobs.pending.take().unwrap();
                let window = self.jobs.pending_window.take();
                if mode == Mode::Photo {
                    self.hide_ui_for_photo_capture();
                }
                self.start(mode, r, prefs, window);
            } else {
                crate::ui::repaint::after(ctx, countdown_delay(left));
            }
        }
        if self.hidden && self.jobs.pending.is_some() {
            self.jobs.pending = None;
            self.jobs.pending_window = None;
            self.bar.countdown = None;
        }
    }
    fn hidden_early_exit(&mut self, ctx: &egui::Context) -> bool {
        if self.hidden && !self.temp_open && self.jobs.pending.is_none() {
            self.bar
                .tick_notices(Instant::now(), self.bar.prefs.seconds, true);
            self.shell.bus.hide();
            self.window_visible = false;
            self.stop_hidden_motion(ctx);
            true
        } else {
            false
        }
    }
    fn sync_nav_drag(&mut self, ctx: &egui::Context) -> bool {
        let was_moving = self.bar.moving_nav;
        if self.bar.moving_nav {
            if self.shell.take_drag_ended() || !ctx.input(|i| i.pointer.primary_down()) {
                self.bar.moving_nav = false;
            } else {
                self.bar.idle_since = None;
            }
        } else {
            self.shell.reset_drag_signals();
        }
        was_moving
    }
    fn stop_hidden_motion(&mut self, ctx: &egui::Context) {
        toolbar::reset_animation(ctx);
        self.feedback.stop_motion();
        crate::ui::repaint::clear(ctx);
    }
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

    fn schedule_repaint(&self, ctx: &egui::Context) {
        let mut wait: Option<Duration> = None;
        let mut add = |delay: Duration| {
            wait = Some(wait.map_or(delay, |current| current.min(delay)));
        };
        if let Some(v) = &self.jobs.video {
            let s = v.control.snapshot();
            if !v.control.ready() || s.stopped {
                add(Duration::from_millis(90));
            } else if !s.paused {
                let elapsed_ms = s.elapsed.as_millis() as u64;
                add(Duration::from_millis(1000 - elapsed_ms % 1000));
                if self.bar.prefs.video.mic {
                    add(Duration::from_millis(60));
                }
                let ui_now = ctx.input(|i| i.time);
                if let Some(fold) = self.bar.fold_delay(ui_now) {
                    add(fold);
                }
            }
        }
        if self
            .bar
            .notices
            .iter()
            .any(|n| !n.collapsed && (n.kind.is_success() || n.ffmpeg || n.kind.collapses()))
        {
            add(Duration::from_millis(90));
        }
        if let Some(delay) = wait {
            crate::ui::repaint::after(ctx, delay);
        }
    }

    pub(super) fn update_busy(&self) -> bool {
        self.jobs.video.is_some()
            || !self.jobs.photos.is_empty()
            || self.jobs.pending.is_some()
            || self.jobs.file_ops > 0
            || self.bar.export.checking
            || self.bar.export.previewing
            || self.bar.recovering
            || self.bar.saving_progress.is_some()
    }

    pub(super) fn check_update(&mut self) {
        if matches!(
            self.bar.update.status,
            crate::core::update::UpdateStatus::Checking
        ) {
            return;
        }
        let Some(channel) = self.bar.update.channel else {
            return;
        };
        if self.bar.update.distribution == Distribution::Msix && self.bar.update.installed.is_none()
        {
            return;
        }
        self.bar.update.begin_check();
        let bus = self.shell.bus.clone();
        match self.bar.update.distribution {
            Distribution::Msix => {
                let Some(pkg) = self.bar.update.installed.clone() else {
                    return;
                };
                std::thread::spawn(move || {
                    let result = crate::features::update::check(&pkg, channel);
                    bus.send(shell::Action::UpdateChecked(result));
                });
            }
            Distribution::Setup => {
                std::thread::spawn(move || {
                    let result = crate::features::update::check_setup(channel);
                    bus.send(shell::Action::SetupUpdateChecked(result));
                });
            }
            Distribution::Portable => {
                let label = self.bar.update.version_label();
                std::thread::spawn(move || {
                    let result = crate::features::update::check_portable(channel, &label);
                    bus.send(shell::Action::PortableUpdateChecked(result));
                });
            }
        }
    }

    pub(super) fn install_update(&mut self) {
        self.bar.update.busy = self.update_busy();
        if !self.bar.update.install_ready() {
            return;
        }
        self.bar.update.install_failed = false;
        match self.bar.update.distribution {
            Distribution::Msix => self.open_update_feed(),
            Distribution::Portable => {
                let url = self
                    .bar
                    .update
                    .download_url
                    .clone()
                    .or_else(|| self.bar.update.release_url.clone())
                    .unwrap_or_else(|| "https://github.com/TinhSsc/rust-shot/releases".to_owned());
                let ok = crate::platform::open::uri(&url);
                self.bar.update.note_install_failed(!ok);
            }
            Distribution::Setup => {
                if self
                    .setup_update
                    .as_ref()
                    .is_some_and(|pending| pending.downloaded)
                {
                    self.apply_setup_update();
                    return;
                }
                let Some(channel) = self.bar.update.channel else {
                    return;
                };
                let Some(info) = self
                    .setup_update
                    .as_ref()
                    .map(|pending| pending.info.clone())
                else {
                    return;
                };
                self.bar.update.installing = true;
                let bus = self.shell.bus.clone();
                std::thread::spawn(move || {
                    let result = crate::features::update::download_setup(channel, &info);
                    bus.send(shell::Action::SetupUpdateDownloaded(result));
                });
            }
        }
    }

    pub(super) fn apply_setup_update(&mut self) {
        let Some(channel) = self.bar.update.channel else {
            return;
        };
        let Some(info) = self
            .setup_update
            .as_ref()
            .map(|pending| pending.info.clone())
        else {
            return;
        };
        self.bar.update.installing = true;
        let bus = self.shell.bus.clone();
        std::thread::spawn(move || {
            let result = crate::features::update::apply_setup(channel, &info);
            bus.send(shell::Action::SetupApplied(result));
        });
    }

    pub(super) fn setup_applied(&mut self, result: Result<(), crate::core::update::UpdateError>) {
        match result {
            Ok(()) => {
                crate::logging::event("UPDATE", "setup-apply");
                self.request_quit();
            }
            Err(error) => {
                self.bar.update.installing = false;
                self.bar.update.install_failed = true;
                crate::logging::event("UPDATE", error.code());
            }
        }
    }

    fn open_update_feed(&mut self) {
        let url = self.bar.update.feed_url();
        let ok = crate::platform::open::uri(url);
        self.bar.update.note_install_failed(!ok);
    }

    fn tick_update(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let busy = self.update_busy();
        self.bar.update.busy = busy;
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
        self.check_update();
    }

    fn take_launch(&mut self) {
        if let Some(mode) = self.launch.take() {
            if let Some(r) = self.bar.prefs.area.filter(|r| {
                r.intersection(self.overlay.screen) == Some(*r) && self.bar.prefs.remember_area
            }) {
                self.bar.set_mode(mode);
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
    #[test]
    fn countdown_delay_wakes_when_displayed_second_changes() {
        assert_eq!(
            countdown_delay(Duration::from_millis(3000)),
            Duration::from_millis(1000)
        );
        assert_eq!(
            countdown_delay(Duration::from_millis(2500)),
            Duration::from_millis(500)
        );
        assert_eq!(
            countdown_delay(Duration::from_millis(3999)),
            Duration::from_millis(999)
        );
        assert_eq!(
            countdown_delay(Duration::from_millis(1)),
            Duration::from_millis(1)
        );
    }
}

/// Hide the NAV during video only when exclusion is unavailable and the user
/// disallows self-capture; `allow_self_capture` must keep the NAV visible.
pub(super) fn hide_nav_during_video(
    excluded: bool,
    allow_self_capture: bool,
    recording: bool,
) -> bool {
    recording && session::hide_when_exclusion_unavailable(excluded, allow_self_capture)
}

include!("frame_update_1.rsinc");

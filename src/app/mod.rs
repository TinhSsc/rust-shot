pub mod border;
pub mod feedback;
use feedback::Cue;
use shell::{Action, Shell};
mod commands;
mod dialog;
#[cfg(test)]
mod esc_oracle_tests;
mod events;
mod export_cmd;
mod ffmpeg_cmd;
mod frame;
#[cfg(test)]
mod hotkey_wake_tests;
mod input;
mod layout;
mod lifecycle;
mod notify;
#[cfg(test)]
mod perf_animation_tests;
#[cfg(test)]
mod perf_tests;
mod prefs;
pub mod region;
mod session;
mod session_done;
mod settings_export_cmd;
pub mod shell;
#[cfg(test)]
mod shortcut_matrix_tests;
mod snap;
mod startup;
#[cfg(test)]
mod state_explore_tests;
pub mod storage;
use crate::features::{capture, recording};
use crate::platform::tooltips::Tooltips;
use crate::{
    platform::overlay::Overlay,
    settings::preferences::{self, Preferences},
    ui::toolbar::{self, Command, Panel},
    Region,
};
use eframe::egui;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    #[default]
    Photo,
    Video,
}
type TrayKey = (
    Option<(bool, bool)>,
    lifecycle::TrayStatus,
    lifecycle::IconState,
    bool,
    bool,
    crate::i18n::Language,
);

pub struct App {
    shell: Shell,
    overlay: Overlay,
    tips: Tooltips,
    bar: toolbar::State,
    hidden: bool,
    minimized: bool,
    tray_hidden: bool,
    jobs: session::Jobs,
    setup_update: Option<crate::features::update::PendingUpdate>,
    anchor: Option<((i32, i32), Option<Region>)>,
    quitting: bool,
    /// Set when an explicit quit starts, so a stuck job cannot block exit forever.
    quit_since: Option<Instant>,
    pos: Option<(i32, i32)>,
    offset: (f32, f32),
    previous: Option<(i32, i32)>,
    /// Sticky above/below choice for the current panel lifecycle; prevents the
    /// NAV from jumping sides when a panel's cached height changes mid-fade.
    panel_side: Option<bool>,
    last_prefs: Preferences,
    feedback: feedback::Feedback,
    last_status: Option<TrayKey>,
    temp_open: bool,
    launch: Option<Mode>,
    pending_save: Option<Preferences>,
    focused: Option<bool>,
    window_visible: bool,
    tray_ok: bool,
    hotkey_show_ok: bool,
    was_visible_before_lock: bool,
    capture_ui_hidden: bool,
    capture_restore_visible: bool,
    /// Next allowed retry of a failed audio source (throttles worker spawns).
    audio_sync_at: Option<Instant>,
}

impl App {
    pub(super) fn apply_self_capture(&mut self) {
        let excluded = !self.bar.prefs.allow_self_capture;
        self.overlay.set_capture_excluded(excluded);
        self.tips.set_capture_excluded(excluded);
        crate::platform::overlay::set_excluded(self.shell.bus.hwnd as _, excluded);
    }

    fn can_restore_ui(&self) -> bool {
        lifecycle::can_hide(self.tray_ok, self.hotkey_show_ok)
    }

    /// Marks an explicit quit and records when it started. Repeated close
    /// requests while waiting for work must not restart or duplicate the exit.
    pub(super) fn begin_quit(&mut self) {
        self.quitting = true;
        self.quit_since.get_or_insert_with(Instant::now);
    }

    /// A failed save cancels only an app-initiated `WaitForWork` close; an
    /// explicit user quit stays in effect so the app remains closable.
    pub(super) fn cancel_wait_quit(&mut self) {
        if self.quit_since.is_none() {
            self.quitting = false;
        }
    }

    fn window_action(&mut self, action: lifecycle::WindowAction) {
        match action {
            lifecycle::WindowAction::ShowWindow => self.show_window(),
            lifecycle::WindowAction::HideWindow => self.hide_window(),
            lifecycle::WindowAction::ToggleWindow => {
                if self.hidden || self.minimized {
                    self.show_window()
                } else {
                    self.hide_window()
                }
            }
            lifecycle::WindowAction::RequestClose => {
                let action =
                    lifecycle::close_action(self.bar.prefs.on_close, self.can_restore_ui());
                self.window_action(action);
            }
            lifecycle::WindowAction::RequestExit => self.request_quit(),
        }
    }

    fn show_window(&mut self) {
        let effect = lifecycle::show_effect(self.hidden || self.minimized, self.minimized);
        self.tray_hidden = false;
        self.hidden = false;
        self.temp_open = false;
        match effect {
            lifecycle::ShowEffect::None => {
                // Visible also includes an obscured window or a stale native state.
                self.window_visible = self.shell.bus.show_and_focus();
            }
            lifecycle::ShowEffect::Focus => {
                self.window_visible = self.shell.bus.show_and_focus();
            }
            lifecycle::ShowEffect::Restore => {
                self.minimized = false;
                self.window_visible = self.shell.bus.restore();
            }
        }
    }

    /// Applies the `Hiển thị biểu tượng` setting immediately: creates or drops
    /// the tray icon, toggles the taskbar button, and brings the NAV back when
    /// no restore path is left.
    fn apply_icon_visibility(&mut self) {
        let visibility = self.bar.prefs.icon_visibility;
        let t = self.bar.prefs.lang.text();
        let tray_ok = self.shell.sync_tray_enabled(visibility.shows_tray(), t);
        self.tray_ok = tray_ok;
        shell::set_taskbar_visible(self.shell.bus.hwnd, visibility.shows_taskbar());
        self.last_status = None;
        if !self.can_restore_ui() {
            self.show_window();
        }
    }

    /// Opens the capture flow for `mode`. Only a hotkey launch while hidden
    /// returns the NAV to the hidden state afterwards; an explicit launch keeps
    /// the window open.
    fn open_mode(&mut self, mode: Mode, from_hotkey: bool) {
        if self.jobs.pending.is_some() || self.jobs.video.is_some() && mode == Mode::Video {
            if from_hotkey {
                crate::logging::event("HOTKEY", "ignored: busy");
                let t = self.bar.prefs.lang.text();
                self.notice_kind(
                    crate::ui::toolbar::NoticeKind::Warning,
                    t.capture_busy.to_owned(),
                    t.wait_or_cancel.to_owned(),
                    None,
                    None,
                );
            }
            return;
        }
        let was_hidden = self.hidden || self.tray_hidden || self.minimized;
        let keep_temp = self.temp_open;
        self.window_action(lifecycle::WindowAction::ShowWindow);
        self.bar.pending_update_panel = false;
        if temp_open_after_show(was_hidden, from_hotkey, keep_temp) {
            self.temp_open = true;
        }
        self.bar.switch_mode(mode);
        if self.jobs.video.is_some() && mode == Mode::Photo {
            self.bar.selection = None;
        }
        self.bar.expand_nav();
        self.bar.panel = Panel::None;
        self.bar.selecting = true;
    }

    fn hide_window(&mut self) {
        if !self.can_restore_ui() {
            // No tray and no Show hotkey: treat "Chạy ẩn" as closing the app so
            // the next launch starts clean, instead of stranding the window.
            crate::logging::event("EXIT", "hide-unavailable-exit");
            self.request_quit();
            return;
        }
        self.jobs.pending = None;
        self.jobs.pending_window = None;
        self.bar.countdown = None;
        self.tray_hidden = true;
        self.temp_open = false;
        self.hide();
    }

    fn activity(&self) -> lifecycle::Activity {
        let recording = self.jobs.status().map(|s| (s.paused, s.stopped));
        let capturing =
            !self.jobs.photos.is_empty() || self.bar.processing || self.jobs.file_ops > 0;
        lifecycle::activity(
            self.jobs.pending.is_some(),
            recording,
            capturing,
            self.bar.recovering,
            self.bar.selecting,
        )
    }

    fn needs_attention(&self) -> bool {
        self.bar.notices.iter().any(|n| {
            matches!(
                n.kind,
                crate::ui::toolbar::NoticeKind::Error
                    | crate::ui::toolbar::NoticeKind::Warning
                    | crate::ui::toolbar::NoticeKind::Pending
                    | crate::ui::toolbar::NoticeKind::Decision
            )
        }) || self.bar.failed_video.is_some()
            || self.bar.save_pending
            || self.shell.errors.iter().any(Option::is_some)
    }
}

/// A hotkey-open keeps `temp_open` when it started hidden or an earlier action
/// in the same frame already marked it; explicit shows clear it.
fn temp_open_after_show(was_hidden: bool, from_hotkey: bool, already_temp: bool) -> bool {
    (was_hidden || already_temp) && from_hotkey
}

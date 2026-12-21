pub mod feedback;
use feedback::Cue;
use shell::{Action, Shell};
mod commands;
mod dialog;
mod events;
mod export_cmd;
mod ffmpeg_cmd;
mod frame;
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
pub mod shell;
mod snap;
mod startup;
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
    tray_hidden: bool,
    jobs: session::Jobs,
    setup_update: Option<crate::features::update::PendingUpdate>,
    anchor: Option<((i32, i32), Option<Region>)>,
    quitting: bool,
    pos: Option<(i32, i32)>,
    offset: (f32, f32),
    previous: Option<(i32, i32)>,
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

    fn window_action(&mut self, action: lifecycle::WindowAction) {
        match action {
            lifecycle::WindowAction::ShowWindow => self.show_window(),
            lifecycle::WindowAction::HideWindow => self.hide_window(),
            lifecycle::WindowAction::ToggleWindow => {
                if self.hidden {
                    self.show_window()
                } else {
                    self.hide_window()
                }
            }
            lifecycle::WindowAction::RequestClose => {
                let action = lifecycle::close_action(self.bar.prefs.on_close);
                self.window_action(action);
            }
            lifecycle::WindowAction::RequestExit => self.request_quit(),
        }
    }

    fn show_window(&mut self) {
        self.tray_hidden = false;
        self.hidden = false;
        self.temp_open = false;
    }

    fn hide_window(&mut self) {
        if !self.can_restore_ui() {
            self.tray_hidden = false;
            self.hidden = false;
            self.temp_open = false;
            let msg = self.bar.prefs.lang.text().hide_unavailable.into();
            self.error(msg);
            return;
        }
        self.jobs.pending = None;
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

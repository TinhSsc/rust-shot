use super::*;
use crate::ui::toolbar::{Notice, NoticeKind, Panel};
use feedback::Cue;
use std::time::{Duration, Instant};
impl App {
    pub(super) fn hide(&mut self) {
        self.bar.panel = Panel::None;
        self.bar.section = false;
        self.bar
            .notices
            .retain(|n| !n.kind.is_success() && n.kind != NoticeKind::Decision);
        self.bar.selecting = false;
        let keep_source = self.jobs.video.is_some() || self.bar.failed_video.is_some();
        self.bar.clear_selection(keep_source);
        self.hidden = true;
        self.minimized = false;
        self.anchor = None;
        self.tips.dismiss();
        self.overlay.hide();
        self.feedback.invalidate_snap();
        self.shell.bus.hide();
        self.window_visible = false;
    }
    pub(super) fn error(&mut self, msg: String) {
        crate::logging::event("ERROR", &msg);
        let title = self.bar.prefs.lang.text().notice_error.into();
        self.notice_kind(NoticeKind::Error, title, msg, None, None)
    }
    pub(super) fn notice(
        &mut self,
        title: String,
        message: String,
        error: bool,
        path: Option<PathBuf>,
        image: Option<std::sync::Arc<image::RgbaImage>>,
    ) {
        self.notice_kind(
            if error {
                NoticeKind::Warning
            } else {
                NoticeKind::Success
            },
            title,
            message,
            path,
            image,
        );
    }
    pub(super) fn notice_kind(
        &mut self,
        kind: NoticeKind,
        title: String,
        message: String,
        path: Option<PathBuf>,
        image: Option<std::sync::Arc<image::RgbaImage>>,
    ) {
        let error = matches!(kind, NoticeKind::Error | NoticeKind::Warning);
        if error {
            if image.is_none() || self.bar.prefs.copy || self.bar.prefs.save_image {
                self.cue(Cue::Error);
            }
        } else if kind == NoticeKind::Success {
            self.cue(Cue::Saved);
        }
        if kind.is_success() && !self.bar.prefs.notices {
            return;
        }
        if matches!(
            kind,
            NoticeKind::Error | NoticeKind::Pending | NoticeKind::Decision
        ) {
            self.cancel_wait_quit();
        }
        let now = Instant::now();
        let total = Duration::from_secs(self.bar.prefs.seconds.into());
        if kind == NoticeKind::Success && self.bar.prefs.notice_group {
            let is_video = path
                .as_ref()
                .is_some_and(|p| p.extension().is_some_and(|e| e == "mp4"));
            if let Some(existing) = self.bar.notices.iter_mut().rev().find(|n| {
                n.kind == NoticeKind::Success
                    && !n.collapsed
                    && !n.error
                    && now.duration_since(n.created) <= Duration::from_secs(2)
                    && n.path
                        .as_ref()
                        .is_some_and(|p| p.extension().is_some_and(|e| e == "mp4"))
                        == is_video
            }) {
                existing.count += 1;
                existing.message = message;
                existing.remaining = total;
                existing.total = total;
                existing.created = now;
                existing.title = title;
                if path.is_some() {
                    existing.path = path;
                }
                self.bar.notice_at = Some(now);
                return;
            }
        }
        self.bar.notice_next += 1;
        let id = self.bar.notice_next;
        self.bar.notice_at = Some(now);
        self.bar.notice_seconds = self.bar.prefs.seconds;
        self.bar.notices.push(Notice {
            id,
            kind,
            rows: Vec::new(),
            retry: None,
            copy_failed: false,
            save_failed: false,
            progress: None,
            ffmpeg: false,
            shortcuts: false,
            title,
            message,
            error,
            path,
            image,
            created: now,
            remaining: total,
            total,
            shown: Duration::ZERO,
            count: 1,
            collapsed: false,
        });
        let enabled = self.bar.prefs.notices;
        self.bar.trim_notices(enabled);
    }
}

impl App {
    /// Warns once at startup that saved shortcuts could not be registered.
    pub(super) fn shortcut_notice(&mut self) {
        let t = self.bar.prefs.lang.text();
        self.notice_kind(
            NoticeKind::Warning,
            t.shortcuts_need_attention.to_owned(),
            t.shortcuts_cannot_register.to_owned(),
            None,
            None,
        );
        // notice_kind always pushes a warning, so this is the notice just created.
        if let Some(n) = self.bar.notices.last_mut() {
            n.shortcuts = true;
        }
    }
    /// Warns once at startup when the saved profile has effectively lost its
    /// default hotkeys (only zero or one core action still active), so the user
    /// can restore them in one click instead of assuming the keys are broken.
    pub(super) fn shortcut_unbound_notice(&mut self) {
        use crate::core::shortcuts::Id;
        let active = [Id::Shot, Id::Record, Id::Pause, Id::Show]
            .into_iter()
            .filter(|id| {
                let item = self.bar.prefs.shortcuts.get(*id);
                item.enabled && self.bar.prefs.shortcuts.binding(*id).is_some()
            })
            .count();
        if active > 1 {
            return;
        }
        let t = self.bar.prefs.lang.text();
        self.notice_kind(
            NoticeKind::Warning,
            t.shortcuts_unbound.to_owned(),
            t.shortcuts_unbound_desc.to_owned(),
            None,
            None,
        );
        if let Some(n) = self.bar.notices.last_mut() {
            n.shortcuts = true;
        }
    }
    /// Shows or updates the single progress notice while FFmpeg is being prepared.
    pub(super) fn ffmpeg_notice(&mut self) {
        use crate::core::ffmpeg::{self, State};
        let state = ffmpeg::state();
        let t = self.bar.prefs.lang.text();
        let existing = self.bar.notices.iter().position(|n| n.ffmpeg);
        match state {
            State::Ready => {
                if let Some(i) = existing {
                    self.bar.notices.remove(i);
                }
            }
            State::Checking | State::Installing { .. } => {
                let progress = match state {
                    State::Installing { done, total } => Some((done, total)),
                    _ => None,
                };
                let title = t.ffmpeg_prepare_title.to_owned();
                let message = t.ffmpeg_prepare_desc.to_owned();
                if let Some(i) = existing {
                    let n = &mut self.bar.notices[i];
                    n.title = title;
                    n.message = message;
                    n.progress = progress;
                    n.error = false;
                    n.kind = NoticeKind::Pending;
                    n.collapsed = false;
                } else {
                    self.bar.notice_next += 1;
                    let id = self.bar.notice_next;
                    let now = Instant::now();
                    self.bar.notice_at = Some(now);
                    self.bar.notices.push(Notice {
                        id,
                        kind: NoticeKind::Pending,
                        rows: Vec::new(),
                        retry: None,
                        copy_failed: false,
                        save_failed: false,
                        progress,
                        ffmpeg: true,
                        shortcuts: false,
                        title,
                        message,
                        error: false,
                        path: None,
                        image: None,
                        created: now,
                        remaining: Duration::from_secs(30),
                        total: Duration::from_secs(30),
                        shown: Duration::ZERO,
                        count: 1,
                        collapsed: false,
                    });
                }
            }
            State::Failed(_) => {
                let title = t.ffmpeg_prepare_title.to_owned();
                let message = t.ffmpeg_prepare_failed.to_owned();
                if let Some(i) = existing {
                    let n = &mut self.bar.notices[i];
                    n.title = title;
                    n.message = message;
                    n.progress = None;
                    n.error = true;
                    n.kind = NoticeKind::Error;
                    n.collapsed = false;
                } else {
                    self.bar.notice_next += 1;
                    let id = self.bar.notice_next;
                    let now = Instant::now();
                    self.bar.notice_at = Some(now);
                    self.bar.notices.push(Notice {
                        id,
                        kind: NoticeKind::Error,
                        rows: Vec::new(),
                        retry: None,
                        copy_failed: false,
                        save_failed: false,
                        progress: None,
                        ffmpeg: true,
                        shortcuts: false,
                        title,
                        message,
                        error: true,
                        path: None,
                        image: None,
                        created: now,
                        remaining: Duration::from_secs(30),
                        total: Duration::from_secs(30),
                        shown: Duration::ZERO,
                        count: 1,
                        collapsed: false,
                    });
                }
            }
        }
    }
}

impl App {
    /// Keeps the preparation notice in sync with the FFmpeg state.
    pub(super) fn tick_ffmpeg(&mut self, ctx: &eframe::egui::Context) {
        use crate::core::ffmpeg::State;
        let state = crate::core::ffmpeg::state();
        let shown = self.bar.notices.iter().any(|n| n.ffmpeg);
        if shown {
            self.ffmpeg_notice();
        }
        if matches!(state, State::Checking | State::Installing { .. }) && shown {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

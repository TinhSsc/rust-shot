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
            self.quitting = false;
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

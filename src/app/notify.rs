use super::*;
use crate::ui::toolbar::{Notice, Panel};
use feedback::Cue;
use std::time::{Duration, Instant};
impl App {
    pub(super) fn hide(&mut self) {
        self.bar.panel = Panel::None;
        self.bar.section = false;
        self.bar.notices.retain(|n| n.error);
        self.bar.selecting = false;
        self.hidden = true;
        self.anchor = None;
        self.tips.dismiss();
        self.overlay.hide();
        self.shell.bus.hide();
    }
    pub(super) fn error(&mut self, msg: String) {
        crate::logging::event("ERROR", &msg);
        let title = self.bar.prefs.lang.text().notice_error.into();
        self.notice(title, msg, true, None, None)
    }
    pub(super) fn notice(
        &mut self,
        title: String,
        message: String,
        error: bool,
        path: Option<PathBuf>,
        image: Option<std::sync::Arc<image::RgbaImage>>,
    ) {
        if error {
            if image.is_none() || self.bar.prefs.copy || self.bar.prefs.save_image {
                self.cue(Cue::Error);
            }
        } else {
            self.cue(Cue::Saved);
        }
        if !error && !self.bar.prefs.notices {
            return;
        }
        if error {
            self.quitting = false;
        }
        if !error {
            self.bar.notices.retain(|n| {
                n.error
                    || n.path
                        .as_ref()
                        .is_some_and(|p| p.extension().is_some_and(|e| e == "mp4"))
                        != path
                            .as_ref()
                            .is_some_and(|p| p.extension().is_some_and(|e| e == "mp4"))
            });
        }
        if self.bar.notices.len() >= 8 {
            if let Some(i) = self
                .bar
                .notices
                .iter()
                .position(|n| n.image.is_none() || !n.error)
            {
                self.bar.notices.remove(i);
            }
        }
        self.bar.notice_at = Some(Instant::now());
        self.bar.notices.push(Notice {
            rows: Vec::new(),
            retry: None,
            copy_failed: false,
            save_failed: false,
            title,
            message,
            error,
            path,
            image,
            until: Instant::now() + Duration::from_secs(self.bar.prefs.seconds.into()),
        });
    }
}

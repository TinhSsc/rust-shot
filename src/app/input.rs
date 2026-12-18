use super::*;
use crate::ui::toolbar::{ExportView, Panel};
use eframe::egui::{self, Key};
impl App {
    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            if self.bar.panel == Panel::Settings && self.bar.group == 5 {
                if self.bar.sc.capture.is_some() {
                    return;
                }
                if self.bar.sc.confirm_all {
                    self.bar.sc.confirm_all = false;
                    return;
                }
                if self.bar.sc.popover.is_some() {
                    self.bar.sc.popover = None;
                    self.bar.sc.retry_id = None;
                    return;
                }
            }
            if self.bar.panel == Panel::Scope && self.bar.scope_sub.is_some() {
                self.bar.scope_sub = None;
            } else if self.bar.panel == Panel::Settings
                && self.bar.group == crate::ui::toolbar::EXPORT_GROUP
            {
                if self.bar.export.view == ExportView::Editor {
                    if self.bar.export.large {
                        self.bar.export.large = false;
                    } else {
                        self.bar.export.editor = None;
                        self.bar.export.view = ExportView::Advanced;
                    }
                } else if self.bar.export.view != ExportView::Basic {
                    self.bar.export.view = ExportView::Basic;
                } else {
                    self.bar.panel = Panel::None;
                }
            } else if self.bar.panel == Panel::Settings && self.bar.section {
                self.bar.section = false
            } else if self.bar.panel != Panel::None {
                self.bar.panel = Panel::None;
                self.bar.section = false
            } else if self.jobs.pending.take().is_some() {
                self.bar.countdown = None;
                self.bar.selecting = true;
            } else if self.bar.selecting {
                self.bar.selecting = false;
                if let Some((_, old)) = self.anchor.take() {
                    self.bar.selection = old;
                }
                if self.jobs.video.is_some() {
                    self.bar.restore_video();
                }
            } else if self.jobs.video.is_none() {
                self.hide()
            }
            return;
        }
        if key(Key::F2) {
            self.bar.panel(Panel::FolderMenu)
        }
        if key(Key::F3) {
            self.bar.panel(Panel::Settings)
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        if self.jobs.pending.is_none()
            && self.jobs.video.is_none()
            && (key(Key::Num1) || key(Key::Num2))
        {
            self.bar.mode = if key(Key::Num1) {
                Mode::Photo
            } else {
                Mode::Video
            };
            self.bar.folded = false;
            self.bar.selecting = self.jobs.video.is_none() || self.bar.mode == Mode::Photo;
        }
        if self.bar.mode == Mode::Video
            && self.bar.panel == Panel::None
            && ctx.input(|i| {
                i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::Key {
                            key: Key::Enter,
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                })
            })
        {
            self.execute(Command::Start);
        }
    }
}

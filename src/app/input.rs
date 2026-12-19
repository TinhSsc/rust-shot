use super::*;
use crate::ui::toolbar::{ExportView, Panel};
use eframe::egui::{self, Key};
impl App {
    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            self.tips.dismiss();
            self.escape_key(ctx);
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
            let target = if key(Key::Num1) {
                Mode::Photo
            } else {
                Mode::Video
            };
            if target != self.bar.mode {
                match self.bar.mode {
                    Mode::Photo => self.bar.photo_draft = self.bar.selection,
                    Mode::Video => {
                        if let Some(r) = self.bar.selection {
                            if self.bar.sources.selected().is_some() {
                                self.bar.sources.update_selected(r);
                            } else {
                                self.bar.sources.add(
                                    crate::core::source::SourceKind::Region,
                                    r,
                                    None,
                                );
                            }
                        }
                    }
                }
                self.bar.mode = target;
                self.bar.selection = match target {
                    Mode::Photo => self.bar.photo_draft,
                    Mode::Video => self.bar.sources.selected().map(|s| s.area),
                };
            }
            self.bar.folded = false;
            self.bar.selecting = self.jobs.video.is_none() || self.bar.mode == Mode::Photo;
        }
        if self.bar.selecting
            && self.bar.panel == Panel::None
            && self.jobs.pending.is_none()
            && !ctx.wants_keyboard_input()
        {
            self.region_keys(ctx);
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

    fn region_keys(&mut self, ctx: &egui::Context) {
        let mods = ctx.input(|i| i.modifiers);
        if mods.command || mods.ctrl {
            if self.bar.mode == Mode::Video
                && ctx.input(|i| i.key_pressed(Key::Z))
                && self.bar.sources.undo()
            {
                self.bar.selection = self.bar.sources.selected().map(|s| s.area);
            }
            if self.bar.mode == Mode::Video
                && ctx.input(|i| i.key_pressed(Key::Y))
                && self.bar.sources.redo()
            {
                self.bar.selection = self.bar.sources.selected().map(|s| s.area);
            }
            return;
        }
        if self.bar.mode == Mode::Video
            && (ctx.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)))
        {
            if let Some(id) = self.bar.sources.selected {
                if self.bar.sources.remove(id) {
                    self.bar.selection = self.bar.sources.selected().map(|s| s.area);
                }
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Tab)) {
            self.bar.keyboard_resize = !self.bar.keyboard_resize;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Space)) {
            if let Some(r) = self.bar.selection {
                self.bar.keyboard_anchor = Some((r.x, r.y));
                self.bar.keyboard_resize = true;
            }
            return;
        }
        let (dx, dy) = ctx.input(|i| {
            let mut dx = 0;
            let mut dy = 0;
            if i.key_pressed(Key::ArrowLeft) {
                dx -= 1;
            }
            if i.key_pressed(Key::ArrowRight) {
                dx += 1;
            }
            if i.key_pressed(Key::ArrowUp) {
                dy -= 1;
            }
            if i.key_pressed(Key::ArrowDown) {
                dy += 1;
            }
            (dx, dy)
        });
        if dx == 0 && dy == 0 {
            return;
        }
        let Some(r) = self.bar.selection else {
            return;
        };
        let screen = self.overlay.screen;
        let updated = if self.bar.keyboard_resize {
            let (ax, ay) = self.bar.keyboard_anchor.unwrap_or((r.x, r.y));
            let mut cx = r.x + r.w;
            let mut cy = r.y + r.h;
            if (ax, ay) == (r.x, r.y) {
                cx = (cx + dx).clamp(ax + 2, screen.x + screen.w);
                cy = (cy + dy).clamp(ay + 2, screen.y + screen.h);
            } else {
                cx = (cx + dx).clamp(screen.x, (ax - 2).max(screen.x + 1));
                cy = (cy + dy).clamp(screen.y, (ay - 2).max(screen.y + 1));
            }
            Region::between((ax, ay), (cx, cy))
        } else {
            let nx = (r.x + dx).clamp(screen.x, screen.x + screen.w - r.w);
            let ny = (r.y + dy).clamp(screen.y, screen.y + screen.h - r.h);
            Some(Region { x: nx, y: ny, ..r })
        };
        if let Some(new_region) = updated {
            self.bar.selection = Some(new_region);
            if self.bar.mode == Mode::Video
                && self.jobs.video.is_none()
                && self.bar.sources.selected().is_some()
            {
                self.bar.sources.update_selected(new_region);
            }
        }
    }
}

impl App {
    fn escape_key(&mut self, _ctx: &egui::Context) {
        if self.bar.panel == Panel::Settings
            && self.bar.group == crate::ui::toolbar::SHORTCUTS_GROUP
        {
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
        } else if self.anchor.is_some() {
            if let Some((_, old)) = self.anchor.take() {
                self.bar.selection = old;
            }
        } else if self.bar.selecting {
            if self.bar.keyboard_anchor.take().is_some() {
                return;
            }
            self.bar.keyboard_resize = false;
            self.bar.selecting = false;
            self.bar.sources.reset_history();
            if let Some((_, old)) = self.anchor.take() {
                self.bar.selection = old;
            }
            if self.jobs.video.is_some() {
                self.bar.restore_video();
            } else if let Some(r) = self.bar.sources.selected().map(|s| s.area) {
                self.bar.selection = Some(r);
            } else {
                self.bar.selection = self.bar.photo_draft;
            }
        } else if self.jobs.video.is_none() {
            self.hide()
        }
    }
}

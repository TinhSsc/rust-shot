use super::*;
use crate::platform::overlay::Drag;
use crate::ui::toolbar::{Command, NoticeKind, Panel};
use shell::Action;
impl App {
    pub(super) fn stop_video(&mut self) {
        if let Some(v) = &self.jobs.video {
            if !v.control.snapshot().stopped {
                self.bar.source = Some(v.area);
                self.bar.restore_video();
                self.anchor = None;
                self.bar.folded = false;
                self.bar.panel = Panel::None;
                self.jobs.stop();
            }
        }
    }
    pub(super) fn execute(&mut self, c: Command) {
        include!("commands_execute_1_body.rsinc");
    }
    pub(super) fn drag(&mut self, scale: f32) {
        let b = self.overlay.screen;
        let mut batch = Vec::new();
        while let Ok(e) = self.overlay.rx.try_recv() {
            batch.push(e);
        }
        for e in coalesce_drags(batch) {
            let (x, y) = match e {
                Drag::Start(x, y) => {
                    self.feedback.snap = [None, None];
                    if self.bar.prefs.effects.snap {
                        self.feedback.tick_snap(true);

                        include!("commands.rsinc");
                    }
                    self.anchor = Some(((x + b.x, y + b.y), self.bar.selection));
                    continue;
                }
                Drag::Cancel => {
                    if let Some((_, old)) = self.anchor.take() {
                        self.bar.selection = old;
                    }
                    self.bar.selecting = false;
                    if self.jobs.video.is_some() && self.bar.mode == Mode::Photo {
                        self.bar.restore_video();
                    }
                    break;
                }
                Drag::Move(x, y) | Drag::End(x, y) => (x, y),
            };
            let Some((start, old)) = self.anchor else {
                continue;
            };
            let end = (x.clamp(0, b.w) + b.x, y.clamp(0, b.h) + b.y);
            let end = if self.bar.prefs.effects.snap && end != start {
                let (x, y) = self.feedback.snap_point(end, scale);
                (x.clamp(b.x, b.x + b.w), y.clamp(b.y, b.y + b.h))
            } else {
                end
            };
            self.bar.selection = if let Some(r) = old {
                r.edit(start, end, b, (7. * scale) as i32)
            } else {
                Region::between(start, end)
            };
            if matches!(e, Drag::End(..)) {
                self.anchor = None;
                match self.bar.selection {
                    Some(r) if start != end => {
                        if self.bar.mode == Mode::Photo && !self.bar.prefs.capture_on_release {
                            self.bar.selection = Some(r);
                            self.bar.selecting = true;
                            self.bar.dragging = false;
                            break;
                        }
                        let video_edit = self.bar.mode == Mode::Video && self.jobs.video.is_none();
                        if video_edit {
                            let margin = (7. * scale) as i32;
                            let editing = old.is_some_and(|o| {
                                start.0 >= o.x - margin
                                    && start.0 <= o.x + o.w + margin
                                    && start.1 >= o.y - margin
                                    && start.1 <= o.y + o.h + margin
                            });
                            if !editing {
                                self.bar.selection_window = None;
                            }
                            let identity = self.bar.selection_window.map(|id| id.to_string());
                            let kind = if identity.is_some() {
                                crate::core::source::SourceKind::Window
                            } else {
                                crate::core::source::SourceKind::Region
                            };
                            if self.bar.prefs.video.multi_source && !editing {
                                self.bar.sources.add(
                                    crate::core::source::SourceKind::Region,
                                    r,
                                    None,
                                );
                            } else if self.bar.sources.selected().is_some() {
                                self.bar.sources.update_selected_source(r, identity);
                            } else {
                                self.bar.sources.add(kind, r, identity);
                            }
                        }
                        if self.bar.accept_region(r) {
                            self.request(r);
                            break;
                        }
                    }
                    _ => self.bar.selection = old,
                }
            }
        }
    }
}

include!("commands.rsinc");

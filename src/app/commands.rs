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
            let margin = (7. * scale) as i32;
            self.bar.selection = if let Some(r) = old {
                let edited = r.edit(start, end, b, margin);
                if shift_down() && r.intersection(b) == Some(r) {
                    edited.map(|new| r.lock_aspect(new, start, b, margin))
                } else {
                    edited
                }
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

/// Holding Shift while resizing locks the current selection's aspect ratio.
fn shift_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};
    unsafe { GetKeyState(VK_SHIFT as i32) < 0 }
}

fn coalesce_drags(
    events: Vec<crate::platform::overlay::Drag>,
) -> Vec<crate::platform::overlay::Drag> {
    let mut out: Vec<crate::platform::overlay::Drag> = Vec::with_capacity(events.len());
    for event in events {
        if let crate::platform::overlay::Drag::Move(nx, ny) = event {
            if let Some(crate::platform::overlay::Drag::Move(x, y)) = out.last_mut() {
                *x = nx;
                *y = ny;
                continue;
            }
        }
        out.push(event);
    }
    out
}

impl App {
    fn retry_deferred(&mut self, session: String) {
        let bus = self.shell.bus.clone();
        let t = *self.bar.prefs.lang.text();
        let options = recording::deferred::RetryOptions {
            keep: self.bar.prefs.keep_source,
            ..Default::default()
        };
        std::thread::spawn(
            move || match recording::deferred::retry_failed(&session, t, options) {
                Ok(outputs) => bus.send(Action::Retried(session, outputs)),
                Err(e) => bus.send(Action::Error(e)),
            },
        );
    }
    fn retry_save(&mut self) {
        if let Some(p) = self.pending_save.take() {
            match p.save() {
                Ok(()) => {
                    self.bar.save_pending = false;
                    self.last_prefs = self.bar.prefs.clone();
                    let title = self.bar.prefs.lang.text().changes_saved.to_owned();
                    self.notice(title, String::new(), false, None, None);
                }
                Err(e) => {
                    self.pending_save = Some(p);
                    self.error(e.to_string());
                    self.bar.save_pending = true;
                }
            }
        }
    }
}

fn copy_text(bus: super::shell::Bus, text: String) {
    std::thread::spawn(move || {
        let result = if crate::core::qa::active() {
            Err("clipboard disabled in QA".to_string())
        } else {
            arboard::Clipboard::new()
                .and_then(|mut c| c.set_text(text))
                .map_err(|e| e.to_string())
        };
        bus.send(Action::Copied(result));
    });
}

fn copy_path(bus: super::shell::Bus, path: std::path::PathBuf) {
    std::thread::spawn(move || {
        let result = if crate::core::qa::active() {
            Err("clipboard disabled in QA".to_string())
        } else {
            arboard::Clipboard::new()
                .and_then(|mut c| c.set_text(path.display().to_string()))
                .map_err(|e| e.to_string())
        };
        bus.send(Action::Copied(result));
    });
}

#[cfg(test)]
mod tests {
    use super::coalesce_drags;
    use crate::platform::overlay::Drag;
    #[test]
    fn coalesce_drags_keeps_only_last_move_between_other_events() {
        let events = coalesce_drags(vec![
            Drag::Start(1, 2),
            Drag::Move(3, 4),
            Drag::Move(5, 6),
            Drag::Move(7, 8),
            Drag::End(9, 10),
            Drag::Move(11, 12),
            Drag::Cancel,
        ]);
        assert_eq!(
            events,
            vec![
                Drag::Start(1, 2),
                Drag::Move(7, 8),
                Drag::End(9, 10),
                Drag::Move(11, 12),
                Drag::Cancel
            ]
        );
    }
}

include!("commands_execute_1.rsinc");

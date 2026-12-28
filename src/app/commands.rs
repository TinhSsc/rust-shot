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
        match c {
            Command::OpenExport(view) => self.open_export(view),
            Command::ExportPersist => {}
            Command::ExportApply => self.apply_export(),
            Command::ExportCancel => {
                self.bar.prefs.export.discard();
                self.bar.video_draft_base = None;
                self.bar.export.issues.clear();
                self.bar.group = 2;
                self.bar.panel = Panel::Settings;
            }
            Command::ExportCheck => self.check_export(),
            Command::ExportPreview => self.preview_export(),
            Command::RetryDeferred(session) => self.retry_deferred(session),
            Command::CopyPath(path) => copy_path(self.shell.bus.clone(), path),
            Command::CopyText(text) => copy_text(self.shell.bus.clone(), text),
            Command::ExportImport => self.import_export(),
            Command::ExportExportJson => self.export_json(),
            Command::PickExportDir(index) => {
                let bus = self.shell.bus.clone();
                let Some((guard, dialog)) =
                    super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
                else {
                    return;
                };
                std::thread::spawn(move || {
                    let _guard = guard;
                    if let Some(dir) = dialog.pick_folder() {
                        bus.send(Action::ExportDir(index, dir));
                    }
                });
            }
            Command::PickExportSource => self.pick_export_source(),
            Command::PickExportBackground(index) => self.pick_export_background(index),
            Command::GrabExportSource => self.grab_export_source(),
            Command::Quit => self.window_action(lifecycle::WindowAction::RequestExit),
            Command::Snapshot => {
                if let Some(area) = self.jobs.video.as_ref().map(|v| v.area).or(self.bar.source) {
                    self.bar.set_mode(Mode::Photo);
                    self.request(area);
                }
            }
            Command::Toggle => self.event(Action::Toggle),
            Command::Stop => self.event(Action::Stop),
            Command::Close => self.window_action(lifecycle::WindowAction::RequestClose),
            Command::Hide => self.window_action(lifecycle::WindowAction::HideWindow),
            Command::StopAndHide => {
                self.stop_video();
                self.window_action(lifecycle::WindowAction::HideWindow);
            }
            Command::Exit => {
                self.stop_video();
                self.bar.panel = Panel::None;
                self.begin_quit();
            }
            Command::RecoverVideo => {
                let Some(source) = self.bar.failed_video.clone() else {
                    return;
                };
                if self.bar.recovering {
                    return;
                }
                let bus = self.shell.bus.clone();
                let Some((guard, dialog)) =
                    super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
                else {
                    return;
                };
                self.bar.recovering = true;
                self.jobs.file_ops += 1;
                let failure = self.bar.prefs.lang.text().recover_video_failed;
                std::thread::spawn(move || {
                    let _guard = guard;
                    let result = if source.is_file() {
                        dialog
                            .set_file_name("recovered.mp4")
                            .add_filter("MP4", &["mp4"])
                            .save_file()
                            .map(|dest| {
                                recording::recover(&source, &dest)
                                    .then_some(dest)
                                    .ok_or_else(|| failure.to_owned())
                            })
                    } else {
                        Some(Err(failure.to_owned()))
                    };
                    bus.send(Action::Recovered(result));
                });
            }
            Command::Dismiss => {
                self.bar.panel = Panel::None;
                self.bar.section = false;
                self.bar.confirm_discard = None;
            }
            Command::RetrySave => self.retry_save(),
            Command::RetryFfmpeg => {
                crate::core::ffmpeg::prepare();
                self.ffmpeg_notice();
            }
            other @ (Command::FfmpegRemove
            | Command::FfmpegReinstall
            | Command::FfmpegUseCustom
            | Command::FfmpegClearCustom
            | Command::FfmpegPickPath) => self.ffmpeg_command(other),
            Command::InstallUpdate => self.install_update(),
            Command::CheckUpdate => self.check_update(),
            Command::OpenUpdatePanel => {
                self.bar.pending_update_panel = false;
                self.bar.panel = Panel::Update;
                self.bar.update_from_about = false;
                self.bar.notices.retain(|n| n.kind != NoticeKind::Update);
            }
            Command::OpenShortcuts => {
                self.window_action(lifecycle::WindowAction::ShowWindow);
                self.bar.panel = Panel::Settings;
                self.bar.group = crate::ui::toolbar::SHORTCUTS_GROUP;
                self.bar.section = false;
                self.bar.notices.retain(|n| !n.shortcuts);
            }
            Command::RestoreShortcuts => {
                let before = self.bar.prefs.shortcuts.clone();
                let mut change = crate::features::shortcuts::ops::restore_all(&before);
                for id in crate::core::shortcuts::Id::ALL {
                    if crate::core::shortcuts::default_text(id).is_some() {
                        change.after.get_mut(id).enabled = true;
                    }
                }
                self.bar.prefs.shortcuts = change.after;
                self.bar.notices.retain(|n| !n.shortcuts);
                crate::logging::event("SHORTCUT", "restore-defaults");
            }
            Command::UninstallApp => {
                if !crate::platform::open::uri("ms-settings:appsfeatures") {
                    let t = self.bar.prefs.lang.text();
                    self.notice_kind(
                        NoticeKind::Error,
                        t.update_uninstall_failed.to_owned(),
                        String::new(),
                        None,
                        None,
                    );
                }
            }
            Command::OpenUrl(url) => {
                let _ = crate::platform::open::uri(&url);
            }
            Command::Cancel => {
                self.jobs.pending = None;
                self.jobs.pending_window = None;
                self.bar.countdown = None;
                self.bar.selecting = true;
                self.bar.panel = Panel::None;
                self.bar.pending_window = None;
            }
            Command::Start => {
                if self.bar.can_start() {
                    self.bar.folded = false;
                    self.request(self.bar.selection.unwrap())
                }
                self.bar.audio_test.cancel();
            }
            Command::Select(r) => {
                self.bar.folded = false;
                self.bar.panel = Panel::None;
                let window = self.bar.pending_window.take();
                self.bar.selection_window = window;
                if self.jobs.video.is_some() {
                    self.bar.set_mode(Mode::Photo)
                }
                let video_edit = self.bar.mode == Mode::Video && self.jobs.video.is_none();
                if video_edit {
                    let identity = window.map(|id| id.to_string());
                    let kind = if identity.is_some() {
                        crate::core::source::SourceKind::Window
                    } else {
                        crate::core::source::SourceKind::Region
                    };
                    self.bar.add_video_source(kind, r, identity);
                }
                if self.bar.accept_region(r) {
                    self.request(r);
                }
            }
            Command::Reset => {
                self.bar.folded = false;
                self.bar.panel = Panel::None;
                self.bar.selection = None;
                if self.bar.failed_video.is_some() || self.jobs.video.is_some() {
                    self.bar.set_mode(Mode::Photo);
                }
                self.bar.reset_scope();
                self.bar.selecting = true;
            }
            other if self.settings_export_cmd(&other) => {}
            other => self.files(other),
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
                    continue;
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

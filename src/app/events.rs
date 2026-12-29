use super::*;
use crate::features::export;
use crate::ui::toolbar::{ExportPayload, ExportView, NoticeKind, Panel};
use feedback::Cue;
use shell::Action;
use std::time::{Duration, Instant};
impl App {
    pub(super) fn event(&mut self, a: Action) {
        match a {
            Action::Key(id) => {
                crate::logging::event("HOTKEY", &format!("pressed id={id}"));
                if let Some(action) = self.shell.resolve(id) {
                    self.event(action)
                } else {
                    crate::logging::event("HOTKEY", "unbound event");
                }
            }
            Action::Show => {
                self.bar.folded = false;
                self.bar.idle_since = None;
                self.window_action(lifecycle::WindowAction::ShowWindow);
                if self.bar.pending_update_panel {
                    self.bar.pending_update_panel = false;
                    self.bar.panel = Panel::Update;
                    self.bar.update_from_about = false;
                }
            }
            Action::Update => {
                self.window_action(lifecycle::WindowAction::ShowWindow);
                self.bar.pending_update_panel = false;
                self.bar.panel = Panel::Update;
                self.bar.update_from_about = false;
            }
            Action::SessionLock => self.session_lock(),
            Action::SessionUnlock => self.session_unlock(),
            Action::SessionEnding => self.session_ending(),
            Action::DisplaysChanged => self.displays_changed(),
            Action::ToggleShow | Action::Collapse | Action::Expand | Action::AddSession => {
                self.nav_shortcut(a)
            }
            Action::Upgrade => {
                crate::logging::event("UPGRADE", "quit-for-newer-build");
                self.request_quit();
            }
            Action::Settings => {
                self.window_action(lifecycle::WindowAction::ShowWindow);
                self.bar.pending_update_panel = false;
                self.bar.panel = Panel::Settings;
                self.bar.section = false;
            }
            Action::Open(mode) => self.open_mode(mode, false),
            Action::HotkeyOpen(mode) => self.open_mode(mode, true),
            Action::VideoKey => {
                if self.jobs.video.is_some() {
                    self.stop_video()
                } else {
                    self.open_mode(Mode::Video, false)
                }
            }
            Action::HotkeyVideoKey => {
                if self.jobs.video.is_some() {
                    self.stop_video()
                } else {
                    self.open_mode(Mode::Video, true)
                }
            }
            Action::Folder(m) => self.execute(Command::Open(
                self.bar.prefs.directories[m as usize].clone(),
            )),
            Action::Toggle => {
                if let Some(v) = &self.jobs.video {
                    v.control.toggle()
                }
            }
            Action::Stop => self.stop_video(),
            Action::Quit => self.window_action(lifecycle::WindowAction::RequestExit),
            Action::Captured(id, area) => {
                if self.jobs.photos.get(&id) == Some(&area)
                    && self.feedback.last_photo.is_none_or(|last| id > last)
                {
                    self.feedback.last_photo = Some(id);
                    if !self.bar.prefs.reduced_motion()
                        && self
                            .feedback
                            .shot
                            .is_none_or(|(_, at)| at.elapsed() >= Duration::from_millis(300))
                    {
                        let now = Instant::now();
                        self.feedback.shot = Some((area, now));
                    }
                    self.cue(Cue::Shutter);
                }
            }
            Action::Photo(id, r) => self.photo_done(id, r),
            Action::Video(id, r) => self.video_done(id, r),
            Action::Directory(i, p) => self.bar.prefs.directories[i] = p,
            Action::Error(e) => self.error(e),
            Action::UpdateChecked(result) => self.finish_update_check(result),
            Action::SetupUpdateChecked(result) => self.finish_setup_update_check(result),
            Action::PortableUpdateChecked(result) => self.finish_portable_update_check(result),
            Action::SetupUpdateDownloaded(result) => self.finish_setup_download(result),
            Action::FfmpegPath(path) => {
                if let Some(path) = path {
                    self.bar.ffmpeg_path = path.display().to_string();
                }
            }
            Action::Session(id, out) => self.session_done(id, out),
            Action::StartupData {
                history,
                sessions,
                pending,
            } => {
                self.bar.history = history;
                self.bar.last_saved = self.bar.history.first().cloned();
                self.bar.sessions = sessions;
                if let Some((session, path)) = pending {
                    self.notice_kind(
                        crate::ui::toolbar::NoticeKind::Pending,
                        self.bar.prefs.lang.text().unfinished_recording.into(),
                        format!("{session} · {}", path.display()),
                        None,
                        None,
                    );
                }
            }
            Action::ExportChecked(report, cache) => {
                self.bar.export.checking = false;
                self.bar.export.check = Some(report);
                self.bar.prefs.export.probe = cache;
            }
            Action::ExportPreviewed(items) => {
                self.bar.export.previewing = false;
                self.bar.export.preview_gen = self.bar.export.preview_gen.wrapping_add(1);
                self.bar.export.previews = Some(
                    items
                        .into_iter()
                        .map(|(name, image)| (name, std::sync::Arc::new(image)))
                        .collect(),
                );
            }
            Action::FileTrashed(path, result) => match result {
                Ok(()) => {
                    self.drop_history_entry(&path);
                    self.bar.permanent = None;
                }
                Err(_) => self.bar.permanent = Some(path),
            },
            Action::FilePermanent(path, result) => match result {
                Ok(()) => self.drop_history_entry(&path),
                Err(e) => self.error(e),
            },
            Action::StartupDone(on, result) => {
                if let Err(e) = result {
                    if self.bar.prefs.startup == on {
                        self.bar.prefs.startup = !on;
                        self.last_prefs.startup = !on;
                    }
                    self.shell.bus.send(Action::Error(e));
                }
            }
            Action::SetupApplied(result) => self.setup_applied(result),
            Action::FfmpegOpDone(op, result) => self.ffmpeg_op_done(op, result),
            Action::ExportImported(result) => self.apply_export_import(result),
            Action::Retried(session, outputs) => {
                let saved = outputs
                    .iter()
                    .filter(|o| o.state == crate::features::recording::BranchState::Saved)
                    .count();
                let mut first = None;
                for output in &outputs {
                    if output.state == crate::features::recording::BranchState::Saved {
                        self.remember(&output.path);
                        first.get_or_insert_with(|| output.path.clone());
                    }
                }
                let title = self.bar.prefs.lang.text().re_exported.to_owned();
                let previous_notice = self.bar.notice_next;
                self.notice(
                    title,
                    format!("{saved}/{}", outputs.len()),
                    saved != outputs.len(),
                    first,
                    None,
                );
                let retry = (saved != outputs.len()).then_some(session.as_str());
                let rows = self.output_rows(&outputs, retry);
                if let Some(notice) = self
                    .bar
                    .notices
                    .last_mut()
                    .filter(|n| n.id > previous_notice)
                {
                    notice.rows = rows;
                }
            }
            Action::ExportDir(index, path) => {
                if let Some(out) = self.bar.prefs.export.draft.outputs.get_mut(index) {
                    out.file.dir = Some(path);
                }
                self.refresh_export_issues();
            }
            Action::ExportSource(result) => {
                self.bar.export.picking_source = false;
                match result {
                    Ok((img, key)) => {
                        if let Some(ed) = &mut self.bar.export.editor {
                            ed.view_ratio = None;
                        }
                        self.bar.export.source = Some(img);
                        self.bar.export.source_key = Some(key);
                        self.bar.export.source_error = None;
                    }
                    Err(e) => self.bar.export.source_error = Some(e),
                }
            }
            Action::ExportBackground(index, path) => {
                self.bar.export.picking_bg = false;
                if let Some(out) = self.bar.prefs.export.draft.outputs.get_mut(index) {
                    let mut comp = out.comp();
                    comp.background = export::Background::Image { path };
                    out.set_comp(comp);
                }
                self.refresh_export_issues();
            }
            Action::Copied(result) => {
                self.jobs.file_ops = self.jobs.file_ops.saturating_sub(1);
                match result {
                    Ok(()) => {
                        let t = self.bar.prefs.lang.text();
                        self.notice(t.notice_copied.into(), t.copied.into(), false, None, None)
                    }
                    Err(e) => self.error(e),
                }
            }
            Action::Recovered(result) => {
                self.jobs.file_ops = self.jobs.file_ops.saturating_sub(1);
                self.bar.recovering = false;
                match result {
                    Some(Ok(path)) => {
                        self.bar.failed_video = None;
                        self.bar
                            .notices
                            .retain(|n| !matches!(n.retry, Some((Mode::Video, _))));
                        self.remember(&path);
                        self.notice(
                            self.bar.prefs.lang.text().video_saved.into(),
                            path.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into(),
                            false,
                            Some(path),
                            None,
                        );
                    }
                    Some(Err(e)) => self.error(e),
                    None => {}
                }
            }
            Action::Saved(r) => {
                self.jobs.file_ops = self.jobs.file_ops.saturating_sub(1);
                let Some(r) = r else { return };
                match r {
                    Ok(p) => {
                        self.remember(&p);
                        let title = self.bar.prefs.lang.text().saved.into();
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        self.notice(title, name, false, Some(p), None)
                    }
                    Err(e) => self.error(e),
                }
            }
        }
    }
}

impl App {
    fn finish_update_check(
        &mut self,
        result: Result<crate::core::update::CheckResult, crate::core::update::UpdateError>,
    ) {
        self.bar.update.finish(result, Instant::now());
        crate::logging::event("UPDATE", self.bar.update.status.code());
        self.notify_update_available();
    }

    fn finish_setup_update_check(
        &mut self,
        result: Result<crate::features::update::SetupCheck, crate::core::update::UpdateError>,
    ) {
        match result {
            Ok(check) => {
                let now = Instant::now();
                if let Some(available) = check.available {
                    self.setup_update = Some(crate::features::update::PendingUpdate {
                        info: available.info,
                        downloaded: false,
                    });
                    self.bar.update.available_text = Some(available.label);
                    self.bar.update.download_url = None;
                    self.bar.update.release_url = None;
                    self.bar.update.finish(
                        Ok(crate::core::update::CheckResult::Available(available.key)),
                        now,
                    );
                } else {
                    self.setup_update = None;
                    self.bar
                        .update
                        .finish(Ok(crate::core::update::CheckResult::UpToDate), now);
                }
            }
            Err(error) => {
                self.setup_update = None;
                self.bar.update.finish(Err(error), Instant::now());
            }
        }
        crate::logging::event("UPDATE", self.bar.update.status.code());
        self.notify_update_available();
    }

    fn finish_portable_update_check(
        &mut self,
        result: Result<crate::features::update::PortableCheck, crate::core::update::UpdateError>,
    ) {
        match result {
            Ok(check) => {
                let now = Instant::now();
                if let Some(available) = check.available {
                    self.bar.update.available_text = Some(available.label);
                    self.bar.update.download_url = check.download_url;
                    self.bar.update.release_url = check.release_url;
                    self.bar.update.finish(
                        Ok(crate::core::update::CheckResult::Available(available.key)),
                        now,
                    );
                } else {
                    self.bar
                        .update
                        .finish(Ok(crate::core::update::CheckResult::UpToDate), now);
                    self.bar.update.release_url = check.release_url;
                }
            }
            Err(error) => self.bar.update.finish(Err(error), Instant::now()),
        }
        crate::logging::event("UPDATE", self.bar.update.status.code());
        self.notify_update_available();
    }

    fn finish_setup_download(&mut self, result: Result<(), crate::core::update::UpdateError>) {
        self.bar.update.installing = false;
        match result {
            Ok(()) => {
                if let Some(pending) = self.setup_update.as_mut() {
                    pending.downloaded = true;
                }
                self.bar.update.install_failed = false;
                if self.update_busy() {
                    return;
                }
                self.apply_setup_update();
            }
            Err(error) => {
                crate::logging::event("UPDATE", error.code());
                self.bar.update.install_failed = true;
            }
        }
    }

    fn notify_update_available(&mut self) {
        let Some(version) = self.bar.update.available_version() else {
            return;
        };
        if !self.bar.update.mark_notified(version) {
            return;
        }
        let t = self.bar.prefs.lang.text();
        let title = t.update_new_version.to_owned();
        let label = self
            .bar
            .update
            .available_label()
            .unwrap_or_else(|| version.to_string());
        let message = format!("{} {label}", t.update_new_version_ready);
        self.notice_kind(NoticeKind::Update, title, message, None, None);
    }

    fn apply_export_import(&mut self, result: Result<ExportPayload, String>) {
        match result {
            Ok(ExportPayload::Set(set)) => {
                self.bar.prefs.export.draft = set;
                self.bar.export.import_error = None;
                self.bar.export.view = ExportView::Basic;
                self.refresh_export_issues();
            }
            Ok(ExportPayload::Templates(list)) => {
                for t in list {
                    if let Some(existing) = self
                        .bar
                        .prefs
                        .export
                        .templates
                        .iter_mut()
                        .find(|e| e.name == t.name)
                    {
                        *existing = t;
                    } else {
                        self.bar.prefs.export.templates.push(t);
                    }
                }
                self.bar.export.import_error = None;
                self.bar.export.view = ExportView::Library;
            }
            Err(e) => {
                self.bar.export.import_error = Some(e);
                self.bar.export.view = ExportView::Library;
            }
        }
    }

    fn nav_shortcut(&mut self, a: Action) {
        match a {
            Action::ToggleShow => self.window_action(lifecycle::WindowAction::ToggleWindow),
            Action::Collapse => {
                self.bar.folded = true;
                self.bar.idle_since = None;
            }
            Action::Expand => {
                self.bar.folded = false;
                if self.bar.prefs.nav_level == crate::settings::preferences::NavLevel::Folded {
                    self.bar.prefs.nav_level = crate::settings::preferences::NavLevel::Full;
                }
            }
            Action::AddSession => {
                self.event(Action::Open(Mode::Video));
            }
            _ => {}
        }
    }
    pub(super) fn request_quit(&mut self) {
        if self.quitting || self.bar.panel == Panel::Quit {
            return;
        }
        crate::logging::event("EXIT", "quit-requested");
        let pending_photo = self
            .bar
            .notices
            .iter()
            .any(|n| n.kind == crate::ui::toolbar::NoticeKind::Pending);
        let plan = lifecycle::exit_plan(lifecycle::ExitSignals {
            activity: self.activity(),
            pending_photo,
            failed_video: self.bar.failed_video.is_some(),
        });
        match plan {
            lifecycle::ExitPlan::ExitNow => self.begin_quit(),
            lifecycle::ExitPlan::ConfirmStopAndSave => {
                self.window_action(lifecycle::WindowAction::ShowWindow);
                self.bar.panel = Panel::Quit;
                self.bar.confirm_discard = None;
            }
            lifecycle::ExitPlan::WaitForWork => {
                self.window_action(lifecycle::WindowAction::ShowWindow);
                self.bar.panel = Panel::Quit;
                self.bar.confirm_discard = None;
            }
        }
    }
}

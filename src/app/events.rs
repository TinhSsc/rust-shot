use super::*;
use crate::features::export;
use crate::ui::toolbar::{ExportPayload, ExportView, NoticeKind, Panel};
use feedback::Cue;
use shell::Action;
use std::time::{Duration, Instant};
impl App {
    pub(super) fn event(&mut self, a: Action) {
        include!("events_event_1_body.rsinc");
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

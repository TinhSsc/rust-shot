use super::*;
use crate::features::shortcuts::ui::Popover as ScPopover;
use shell::Action;
impl App {
    pub(super) fn preferences(&mut self) -> bool {
        self.bar.prefs.mode = self.bar.mode;
        if self.bar.prefs == self.last_prefs {
            return false;
        }
        if self.bar.prefs.pinned && !self.last_prefs.pinned {
            self.bar.folded = false;
        }
        if self.bar.prefs.remember_position && !self.last_prefs.remember_position {
            self.bar.prefs.position = self.pos;
        }
        if !self.bar.prefs.remember_position {
            self.bar.prefs.position = None;
        }
        if self.bar.prefs.allow_self_capture != self.last_prefs.allow_self_capture {
            self.apply_self_capture();
        }
        if self.bar.prefs.icon_visibility != self.last_prefs.icon_visibility {
            self.apply_icon_visibility();
        }
        let p = &mut self.bar.prefs;
        if p.always_on_top != self.last_prefs.always_on_top {
            self.overlay.set_topmost(p.always_on_top);
            super::startup::apply_topmost(self.shell.bus.hwnd, p.always_on_top);
        }
        if p.startup != self.last_prefs.startup {
            let on = p.startup;
            let bus = self.shell.bus.clone();
            std::thread::spawn(move || {
                let result = storage::startup(on);
                bus.send(Action::StartupDone(on, result));
            });
        }
        let sc_before = self.last_prefs.shortcuts.clone();
        let sc_after = p.shortcuts.clone();
        let sc_changed = sc_before != sc_after;
        let sc_registered = if sc_changed {
            self.apply_shortcut_change(&sc_before, &sc_after)
        } else {
            false
        };
        if self.bar.prefs.lang != self.last_prefs.lang {
            self.last_status = None;
        }
        let snapshot = self.bar.prefs.clone();
        if let Err(e) = snapshot.save() {
            if sc_registered {
                let _ = self.shell.apply(&sc_after, &sc_before);
                self.bar.sc_errors = self.shell.errors.clone();
                self.bar.prefs.shortcuts = sc_before;
                self.bar.sc.toast = None;
                self.bar.sc.undo = None;
                self.bar.sc.retry_id = None;
                crate::logging::event("SHORTCUT", "save failed, rolled back");
            }
            self.pending_save = Some(snapshot.clone());
            self.bar.save_pending = true;
            let title = self.bar.prefs.lang.text().save_changes_failed.into();
            self.notice_kind(
                crate::ui::toolbar::NoticeKind::Warning,
                title,
                e.to_string(),
                None,
                None,
            );
        }
        self.last_prefs = self.bar.prefs.clone();
        sc_changed
    }

    fn apply_shortcut_change(
        &mut self,
        sc_before: &crate::core::shortcuts::Shortcuts,
        sc_after: &crate::core::shortcuts::Shortcuts,
    ) -> bool {
        let all = self.bar.sc.pending_all;
        self.bar.sc.pending_all = false;
        match self.shell.apply(sc_before, sc_after) {
            Ok(()) => {
                self.bar.sc_errors = self.shell.errors.clone();
                self.bar.sc.retry_id = None;
                crate::logging::event(
                    "SHORTCUT",
                    &format!("apply ok ids={:?}", changed_ids(sc_before, sc_after)),
                );
                true
            }
            Err(failure) => {
                let id = failure.id();
                let staged = sc_after.binding(id);
                let retry = self.bar.sc.retry_id == Some(id)
                    || matches!(
                        self.bar.sc.popover,
                        Some(ScPopover::External { retry: true, .. })
                    );
                crate::logging::event(
                    "SHORTCUT",
                    &format!("apply failed id={} reason={:?}", id.key(), failure),
                );
                self.bar.prefs.shortcuts = sc_before.clone();
                self.bar.sc_errors = self.shell.errors.clone();
                self.bar.sc.capture = None;
                self.bar.sc.toast = None;
                self.bar.sc.undo = None;
                if let Some(staged) = staged {
                    let taken = matches!(failure, crate::platform::hotkeys::Failure::Taken(_));
                    self.bar.sc.popover = Some(crate::features::shortcuts::ui::Popover::External {
                        id,
                        staged,
                        retry,
                        all,
                        taken,
                    });
                }
                false
            }
        }
    }
}

fn changed_ids(
    before: &crate::core::shortcuts::Shortcuts,
    after: &crate::core::shortcuts::Shortcuts,
) -> Vec<&'static str> {
    crate::core::shortcuts::Id::ALL
        .into_iter()
        .filter(|id| before.get(*id) != after.get(*id))
        .map(|id| id.key())
        .collect()
}

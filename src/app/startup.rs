use super::*;
use crate::platform::overlay::Overlay;
use crate::settings::preferences::{self, Preferences};
use crate::ui::toolbar;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use shell::Shell;
impl App {
    include!("startup_new_1.rsinc");
    fn show_startup_notices(&mut self, prefs: &Preferences) {
        if let Some(issue) = &prefs.load_issue {
            let msg = issue.text(prefs.lang == crate::i18n::Language::Vi);
            self.notice_kind(
                crate::ui::toolbar::NoticeKind::Warning,
                prefs.lang.text().notice_error.into(),
                msg,
                None,
                None,
            );
        }
    }
}

fn load_history() -> Vec<std::path::PathBuf> {
    preferences::config()
        .ok()
        .and_then(|d| std::fs::read(d.join("history.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn startup_bar(prefs: &Preferences, shell: &Shell, autostart: bool) -> toolbar::State {
    let mut bar = toolbar::State {
        history: Vec::new(),
        sessions: Vec::new(),
        sc_errors: shell.errors.clone(),
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        update: crate::core::update::UpdateUi::from_identity(
            crate::features::update::detect_installed(),
        ),
        ..toolbar::State::idle(prefs.clone())
    };
    if autostart {
        bar.selecting = false;
        bar.panel = crate::ui::toolbar::Panel::None;
    }
    if !prefs.remember_mode {
        bar.set_mode(Mode::Photo);
    }
    if !autostart && !prefs.shortcuts_tour_done && !crate::core::qa::active() {
        bar.panel = crate::ui::toolbar::Panel::ShortcutSetup;
        bar.folded = false;
        bar.selecting = false;
    }
    bar
}

fn startup_launch(prefs: &Preferences, autostart: bool) -> Option<Mode> {
    if autostart {
        return None;
    }
    match prefs.on_launch {
        crate::settings::preferences::LaunchAction::Photo => Some(Mode::Photo),
        crate::settings::preferences::LaunchAction::Video => Some(Mode::Video),
        crate::settings::preferences::LaunchAction::Nothing => None,
    }
}

pub(super) fn apply_topmost(hwnd: isize, always_on_top: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    let insert_after = if always_on_top {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    unsafe {
        SetWindowPos(
            hwnd as _,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_history_is_loaded_on_demand() {
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-startup-{}-{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let _env = crate::core::export::env_lock();
        let _cfg = crate::core::export::set_config_dir(&dir);
        let path = std::path::PathBuf::from("C:/shots/a.png");
        std::fs::write(
            dir.join("history.json"),
            serde_json::to_vec(&vec![path.clone()]).unwrap(),
        )
        .unwrap();
        assert_eq!(load_history(), vec![path]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

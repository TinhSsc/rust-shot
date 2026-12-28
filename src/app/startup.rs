use super::*;
use crate::platform::overlay::Overlay;
use crate::settings::preferences::{self, Preferences};
use crate::ui::toolbar;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use shell::Shell;
impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        prefs: Preferences,
        autostart: bool,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let RawWindowHandle::Win32(handle) = cc.window_handle()?.as_raw() else {
            unreachable!()
        };
        let hwnd = handle.hwnd.get();
        crate::instance::attach_hwnd(hwnd);
        toolbar::setup(&cc.egui_ctx);
        cc.egui_ctx.set_theme(eframe::egui::ThemePreference::Dark);
        let previous = cc.egui_ctx.style();
        catppuccin_egui::set_theme(&cc.egui_ctx, catppuccin_egui::MOCHA);
        crate::core::theme::install_mocha(&cc.egui_ctx, previous);
        crate::core::theme::apply_theme(&cc.egui_ctx, prefs.theme);
        let t = prefs.lang.text();
        let tray_enabled = prefs.icon_visibility.shows_tray();
        let mut shell = Shell::new(cc.egui_ctx.clone(), hwnd, prefs.lang, tray_enabled);
        shell.bind(&prefs);
        let tray_ok = shell.tray_ok;
        let shell_qa_disabled = shell.tray_qa_disabled;
        let hotkey_show_ok = shell.hotkey_show_ok;
        let can_restore_ui = crate::app::lifecycle::can_hide(tray_ok, hotkey_show_ok);
        let hidden = autostart && can_restore_ui;
        crate::app::shell::set_taskbar_visible(hwnd, prefs.icon_visibility.shows_taskbar());
        let mut overlay = Overlay::new(hwnd as _, cc.egui_ctx.clone()).map_err(|e| {
            crate::logging::event("OVERLAY_ERROR", &e.to_string());
            format!("{} · {e}", t.overlay_error)
        })?;
        crate::logging::event(
            "OVERLAY",
            &format!("screen={}x{}", overlay.screen.w, overlay.screen.h),
        );
        let mut prefs = prefs;
        if crate::core::qa::active() {
            prefs.copy = false;
            prefs.startup = false;
        } else {
            storage::migrate_packaged_startup(&mut prefs);
        }
        prefs
            .export
            .apply_default_template_lang(prefs.lang == crate::i18n::Language::Vi);
        prefs.area = prefs
            .area
            .filter(|r| r.intersection(overlay.screen) == Some(*r) && prefs.remember_area);
        let pos = prefs.position.filter(|_| prefs.remember_position);
        let mut bar = startup_bar(&prefs, &shell, autostart);
        let upgraded = crate::features::update::note_startup_version(
            &mut bar.prefs.last_run_version,
            &bar.update,
        );
        bar.pending_update_panel = upgraded && hidden;
        if upgraded && !hidden {
            bar.panel = crate::ui::toolbar::Panel::Update;
            bar.update_from_about = false;
        }
        crate::logging::event(
            "NAV",
            &format!(
                "mode={} selecting={}",
                if bar.mode == Mode::Video {
                    "video"
                } else {
                    "photo"
                },
                bar.selecting
            ),
        );
        apply_topmost(hwnd, prefs.always_on_top);
        overlay.set_topmost(prefs.always_on_top);
        let launch = startup_launch(&prefs, autostart);
        let mut app = Self {
            shell,
            overlay,
            tips: crate::platform::tooltips::Tooltips::new(hwnd as _),
            bar,
            hidden,
            minimized: false,
            tray_hidden: hidden,
            jobs: Default::default(),
            setup_update: None,
            anchor: None,
            quitting: false,
            quit_since: None,
            pos,
            offset: (0., 0.),
            previous: None,
            panel_side: None,
            last_prefs: prefs.clone(),
            last_status: None,
            feedback: Default::default(),
            temp_open: false,
            launch,
            pending_save: None,
            focused: None,
            window_visible: !hidden,
            tray_ok,
            hotkey_show_ok,
            was_visible_before_lock: false,
        };
        app.apply_self_capture();
        if !hidden {
            app.show_startup_notices(&prefs);
        }
        if !tray_ok && !shell_qa_disabled && tray_enabled {
            app.notice_kind(
                crate::ui::toolbar::NoticeKind::Warning,
                prefs.lang.text().notice_error.into(),
                prefs.lang.text().tray_error.into(),
                None,
                None,
            );
        }
        if app.shell.errors.iter().any(Option::is_some) {
            app.shortcut_notice();
        }
        app.shortcut_unbound_notice();
        if !autostart {
            crate::features::recording::warm_encoder_probe();
        }
        crate::core::ffmpeg::prepare();
        let bus = app.shell.bus.clone();
        std::thread::spawn(move || {
            bus.send(Action::StartupData {
                history: load_history(),
                sessions: storage::load_sessions(),
                pending: crate::features::recording::manifest::Manifest::pending_scan()
                    .into_iter()
                    .find(|m| !m.all_settled())
                    .map(|m| (m.session_id, m.source_path)),
            });
        });
        Ok(app)
    }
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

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
        toolbar::setup(&cc.egui_ctx);
        let t = prefs.lang.text();
        let mut shell = match Shell::new(cc.egui_ctx.clone(), hwnd, t) {
            Ok(shell) => shell,
            Err(e) => {
                crate::logging::event("SHELL_ERROR", &e.to_string());
                return Err(e);
            }
        };
        shell.bind(&prefs);
        let overlay = match Overlay::new(hwnd as _, cc.egui_ctx.clone()) {
            Ok(overlay) => overlay,
            Err(e) => {
                crate::logging::event("OVERLAY_ERROR", &e.to_string());
                return Err(format!("{} · {e}", t.overlay_error).into());
            }
        };
        crate::logging::event(
            "OVERLAY",
            &format!("screen={}x{}", overlay.screen.w, overlay.screen.h),
        );
        let mut prefs = prefs;
        prefs.area = prefs
            .area
            .filter(|r| r.intersection(overlay.screen) == Some(*r) && prefs.remember_area);
        crate::logging::event(
            "SETTINGS",
            &format!(
                "mode={} remember_area={}",
                if prefs.mode == Mode::Video {
                    "video"
                } else {
                    "photo"
                },
                prefs.remember_area
            ),
        );
        let history = preferences::config()
            .ok()
            .and_then(|d| std::fs::read(d.join("history.json")).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let pos = prefs.position.filter(|_| prefs.remember_position);
        let mut bar = toolbar::State {
            history,
            sessions: storage::load_sessions(),
            sc_errors: shell.errors.clone(),
            shortcuts_page: Some(crate::features::shortcuts::adapter::page),
            export_page: Some(crate::features::export::adapter::page),
            ..toolbar::State::idle(prefs.clone())
        };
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
        if autostart {
            bar.selecting = false;
        }
        Ok(Self {
            shell,
            overlay,
            tips: crate::platform::tooltips::Tooltips::new(hwnd as _),
            bar,
            hidden: false,
            tray_hidden: false,
            jobs: Default::default(),
            anchor: None,
            quitting: false,
            pos,
            offset: (0, 0),
            previous: None,
            last_prefs: prefs,
            last_status: None,
            feedback: Default::default(),
        })
    }
}

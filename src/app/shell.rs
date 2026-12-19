use crate::core::shortcuts::{Id, Shortcuts};
use crate::platform::hotkeys::{Failure, Registry};
use crate::{
    features::export::{probe::CheckReport, ProbeCache},
    i18n::Text,
    ui::toolbar::ExportPayload,
    Mode,
};
use eframe::egui;
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub enum Action {
    Show,
    ToggleShow,
    Collapse,
    Expand,
    AddSession,
    Upgrade,
    Open(Mode),
    VideoKey,
    Folder(Mode),
    Settings,
    Quit,
    Toggle,
    Stop,
    Key(u32),
    Captured(u64, crate::Region),
    Photo(u64, Result<crate::features::capture::Output, String>),
    Video(u64, Result<String, String>),
    Directory(usize, PathBuf),
    Saved(Option<Result<PathBuf, String>>),
    Recovered(Option<Result<PathBuf, String>>),
    Copied(Result<(), String>),
    Session(u64, crate::features::recording::SessionOutcome),
    StartupData {
        history: Vec<PathBuf>,
        sessions: Vec<crate::core::session::SessionRecord>,
        pending: Option<(String, PathBuf)>,
    },
    ExportChecked(CheckReport, ProbeCache),
    ExportPreviewed(Vec<(String, image::RgbaImage)>),
    ExportImported(Result<ExportPayload, String>),
    ExportDir(usize, PathBuf),
    ExportSource(Result<(std::sync::Arc<image::RgbaImage>, String), String>),
    ExportBackground(usize, PathBuf),
    Retried(String, Vec<crate::features::recording::OutputResult>),
    UpdateChecked(Result<crate::core::update::CheckResult, crate::core::update::UpdateError>),
    Error(String),
}
#[derive(Clone)]
pub struct Bus {
    tx: Sender<Action>,
    ctx: egui::Context,
    pub hwnd: isize,
}
fn focuses(action: &Action) -> bool {
    matches!(
        action,
        Action::Show | Action::Open(_) | Action::Settings | Action::Quit
    )
}
impl Bus {
    pub fn send(&self, action: Action) {
        let focus = focuses(&action);
        if self.tx.send(action).is_ok() {
            if focus {
                unsafe {
                    if crate::core::qa::active() {
                        ShowWindowAsync(self.hwnd as _, SW_SHOWNOACTIVATE);
                    } else {
                        ShowWindowAsync(self.hwnd as _, SW_SHOW);
                        SetForegroundWindow(self.hwnd as _);
                    }
                }
            }
            self.ctx.request_repaint();
        }
    }
    pub fn show_no_activate(&self) {
        unsafe {
            ShowWindowAsync(self.hwnd as _, SW_SHOWNOACTIVATE);
        }
    }
    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd as _, SW_HIDE);
        }
    }
}
pub(super) struct DragSignals {
    moved: AtomicBool,
    ended: AtomicBool,
}
impl DragSignals {
    fn new() -> Self {
        Self {
            moved: AtomicBool::new(false),
            ended: AtomicBool::new(false),
        }
    }
    pub(super) fn on_message(&self, msg: u32) -> bool {
        match msg {
            WM_MOVE | WM_WINDOWPOSCHANGED => {
                self.moved.store(true, Ordering::Release);
                true
            }
            WM_EXITSIZEMOVE => {
                self.ended.store(true, Ordering::Release);
                true
            }
            _ => false,
        }
    }
    pub(super) fn take_ended(&self) -> bool {
        self.ended.swap(false, Ordering::AcqRel)
    }
    pub(super) fn reset(&self) {
        self.moved.store(false, Ordering::Release);
        self.ended.store(false, Ordering::Release);
    }
}

struct Wake {
    bus: Bus,
    signals: DragSignals,
}

pub struct Shell {
    wake: Box<Wake>,
    pub bus: Bus,
    pub rx: Receiver<Action>,
    tray: Option<TrayIcon>,
    registry: Registry,
    pub errors: [Option<Failure>; crate::core::shortcuts::COUNT],
    stop: MenuItem,
    pause: MenuItem,
    labels: [MenuItem; 5],
}

fn icon(active: bool, paused: bool) -> tray_icon::Icon {
    let mut rgba = Vec::new();
    for y in -16..16i32 {
        for x in -16..16i32 {
            let d = x * x + y * y;
            rgba.extend_from_slice(if d > 225 {
                &[0, 0, 0, 0]
            } else if paused {
                &[245, 166, 20, 255]
            } else if active {
                &[245, 60, 68, 255]
            } else if (42..90).contains(&d) {
                &[255, 255, 255, 255]
            } else {
                &[22, 138, 140, 255]
            });
        }
    }
    tray_icon::Icon::from_rgba(rgba, 32, 32).unwrap()
}

unsafe extern "system" fn wake(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    _: usize,
    data: usize,
) -> isize {
    let wake = &*(data as *const Wake);
    if msg == WM_APP + 77 {
        wake.bus.send(Action::Show);
        return 0;
    }
    if msg == crate::instance::UPGRADE {
        wake.bus.send(Action::Upgrade);
        return 0;
    }
    if msg == WM_SETTINGCHANGE || msg == WM_THEMECHANGED {
        crate::platform::accessibility::refresh();
        wake.bus.ctx.request_repaint();
    } else if msg == WM_DISPLAYCHANGE {
        crate::platform::overlay::invalidate_displays();
        wake.bus.ctx.request_repaint();
    } else if wake.signals.on_message(msg) {
        wake.bus.ctx.request_repaint();
    }
    windows_sys::Win32::UI::Shell::DefSubclassProc(hwnd, msg, wp, lp)
}
impl Drop for Shell {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::UI::Shell::RemoveWindowSubclass(self.bus.hwnd as _, Some(wake), 7);
        }
    }
}
impl Shell {
    pub fn new(
        ctx: egui::Context,
        hwnd: isize,
        t: &'static Text,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let (tx, rx) = mpsc::channel();
        let bus = Bus { tx, ctx, hwnd };
        let photo = MenuItem::with_id("photo", t.shot, true, None);
        let stop = MenuItem::with_id("video", t.record, true, None);
        let pause = MenuItem::with_id("pause", t.pause, false, None);
        let quit = MenuItem::with_id("exit", t.quit, true, None);
        let pictures = MenuItem::with_id("pictures", t.pictures, true, None);
        let videos = MenuItem::with_id("videos", t.videos, true, None);
        let settings = MenuItem::with_id("settings", t.options, true, None);
        let menu =
            Menu::with_items(&[&photo, &pause, &stop, &pictures, &videos, &settings, &quit])?;
        let qa = crate::core::qa::active();
        let tray = if qa {
            None
        } else {
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_icon(icon(false, false))
                .with_tooltip(t.open)
                .build()?;
            let b = bus.clone();
            MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                b.send(match e.id.0.as_str() {
                    "pause" => Action::Toggle,
                    "exit" => Action::Quit,
                    "settings" => Action::Settings,
                    "pictures" => Action::Folder(Mode::Photo),
                    "videos" => Action::Folder(Mode::Video),
                    "video" => Action::VideoKey,
                    _ => Action::Open(Mode::Photo),
                })
            }));
            let b = bus.clone();
            TrayIconEvent::set_event_handler(Some(move |e| {
                if matches!(
                    e,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    b.send(Action::Show)
                }
            }));
            Some(tray)
        };
        let registry = Registry::new()?;
        if !qa {
            let b = bus.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    b.send(Action::Key(event.id))
                }
            }));
        }
        let state = Box::new(Wake {
            bus: bus.clone(),
            signals: DragSignals::new(),
        });
        unsafe {
            windows_sys::Win32::UI::Shell::SetWindowSubclass(
                hwnd as _,
                Some(wake),
                7,
                &*state as *const Wake as usize,
            );
        }
        Ok(Self {
            wake: state,
            bus,
            rx,
            tray,
            registry,
            errors: Default::default(),
            stop,
            pause,
            labels: [photo, pictures, videos, settings, quit],
        })
    }
    pub(crate) fn take_drag_ended(&self) -> bool {
        self.wake.signals.take_ended()
    }
    pub(crate) fn reset_drag_signals(&self) {
        self.wake.signals.reset();
    }
    pub fn resolve(&self, id: u32) -> Option<Action> {
        Some(match self.registry.action(id)? {
            Id::Shot => Action::Open(Mode::Photo),
            Id::Record => Action::VideoKey,
            Id::Pause => Action::Toggle,
            Id::Stop => Action::Stop,
            Id::Show => Action::Show,
            Id::AddSession => Action::AddSession,
            Id::ToggleShow => Action::ToggleShow,
            Id::Collapse => Action::Collapse,
            Id::Expand => Action::Expand,
        })
    }
    pub fn bind(&mut self, p: &crate::settings::preferences::Preferences) {
        self.registry.sync(&p.shortcuts);
        self.errors = self.registry.errors();
    }

    pub fn apply(&mut self, before: &Shortcuts, after: &Shortcuts) -> Result<(), Failure> {
        let result = self.registry.apply(before, after);
        self.errors = self.registry.errors();
        result
    }

    pub fn sync(&mut self, t: &'static Text, status: Option<crate::core::clock::Snapshot>) {
        for (item, label) in self
            .labels
            .iter()
            .zip([t.shot, t.pictures, t.videos, t.options, t.quit])
        {
            item.set_text(label);
        }
        let active = status.is_some();
        let paused = status.is_some_and(|s| s.paused);
        let saving = status.is_some_and(|s| s.stopped);
        self.pause.set_enabled(active && !saving);
        self.pause.set_text(if paused { t.resume } else { t.pause });
        self.stop.set_enabled(!saving);
        self.stop.set_text(if saving {
            t.saving
        } else if active {
            t.stop
        } else {
            t.record
        });
        if let Some(tray) = &self.tray {
            let _ = tray.set_icon(Some(icon(active, paused)));
            let _ = tray.set_tooltip(Some(if saving {
                t.saving
            } else if paused {
                t.paused
            } else if active {
                t.active
            } else {
                t.open
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_raise_only_happens_for_explicit_user_actions() {
        assert!(focuses(&Action::Show));
        assert!(focuses(&Action::Open(crate::Mode::Photo)));
        assert!(focuses(&Action::Settings));
        assert!(focuses(&Action::Quit));
        assert!(!focuses(&Action::Captured(1, crate::Region::default())));
        assert!(!focuses(&Action::Copied(Ok(()))));
        assert!(!focuses(&Action::StartupData {
            history: vec![],
            sessions: vec![],
            pending: None,
        }));
        assert!(!focuses(&Action::UpdateChecked(Err(
            crate::core::update::UpdateError::Network
        ))));
    }

    #[test]
    fn drag_signals_mark_move_and_end_without_sticking() {
        let s = DragSignals::new();
        assert!(!s.on_message(WM_MOUSEMOVE));
        assert!(!s.take_ended());
        assert!(s.on_message(WM_MOVE));
        assert!(s.on_message(WM_WINDOWPOSCHANGED));
        assert!(s.on_message(WM_EXITSIZEMOVE));
        assert!(s.take_ended());
        assert!(!s.take_ended());
        s.reset();
        assert!(s.on_message(WM_MOVE));
        assert!(s.on_message(WM_EXITSIZEMOVE));
        assert!(s.take_ended());
        s.reset();
        assert!(!s.take_ended());
    }
}

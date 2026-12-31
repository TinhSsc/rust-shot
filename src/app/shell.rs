use crate::app::lifecycle::{IconState, TrayStatus};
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
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug)]
pub enum FfmpegOp {
    Remove,
    Reinstall,
    UseCustom,
}

pub enum Action {
    Show,
    ToggleShow,
    Collapse,
    Expand,
    AddSession,
    Upgrade,
    Open(Mode),
    HotkeyOpen(Mode),
    VideoKey,
    HotkeyVideoKey,
    Folder(Mode),
    Settings,
    Update,
    Quit,
    Toggle,
    Stop,
    SessionLock,
    SessionUnlock,
    SessionEnding,
    DisplaysChanged,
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
    SetupUpdateChecked(
        Result<crate::features::update::SetupCheck, crate::core::update::UpdateError>,
    ),
    PortableUpdateChecked(
        Result<crate::features::update::PortableCheck, crate::core::update::UpdateError>,
    ),
    SetupUpdateDownloaded(Result<(), crate::core::update::UpdateError>),
    SetupApplied(Result<(), crate::core::update::UpdateError>),
    FfmpegPath(Option<PathBuf>),
    FfmpegOpDone(FfmpegOp, Result<PathBuf, String>),
    FileTrashed(PathBuf, Result<(), String>),
    FilePermanent(PathBuf, Result<(), String>),
    StartupDone(bool, Result<(), String>),
    Error(String),
}
#[derive(Clone)]
pub struct Bus {
    tx: SyncSender<Action>,
    ctx: egui::Context,
    pub hwnd: isize,
    pub dragging: Arc<AtomicBool>,
}
fn focuses(action: &Action) -> bool {
    matches!(
        action,
        Action::Show
            | Action::Open(_)
            | Action::HotkeyOpen(_)
            | Action::Settings
            | Action::Update
            | Action::Quit
    )
}
fn raises_window(action: &Action, dragging: bool) -> bool {
    focuses(action) && !dragging
}
/// Any global hotkey press must wake a hidden NAV: winit suppresses redraws
/// while the window is hidden, so `ctx.request_repaint()` alone cannot make
/// `App::update` drain the action channel.
pub(super) fn should_wake_hidden(action: &Action, dragging: bool) -> bool {
    !dragging && (focuses(action) || matches!(action, Action::Key(_) | Action::HotkeyVideoKey))
}
/// Synchronous show with a visibility check; returns the real Win32 state so
/// callers never mark `window_visible = true` on a failed `ShowWindowAsync`.
fn show_window_now(hwnd: isize, focus: bool) -> bool {
    unsafe {
        let iconic = IsIconic(hwnd as _) != 0;
        if focus && !crate::core::qa::active() {
            let cmd = if iconic { SW_RESTORE } else { SW_SHOW };
            ShowWindow(hwnd as _, cmd);
            let accepted = SetForegroundWindow(hwnd as _) != 0;
            let foreground = GetForegroundWindow() == hwnd as _;
            if !accepted || !foreground {
                crate::logging::event("WINDOW", "foreground not confirmed");
            }
        } else {
            let cmd = if iconic {
                SW_RESTORE
            } else {
                SW_SHOWNOACTIVATE
            };
            ShowWindow(hwnd as _, cmd);
        }
        if IsWindowVisible(hwnd as _) == 0 {
            ShowWindow(hwnd as _, SW_SHOW);
        }
        IsWindowVisible(hwnd as _) != 0 && IsIconic(hwnd as _) == 0
    }
}
impl Bus {
    pub fn send(&self, action: Action) {
        let dragging = self.dragging.load(Ordering::Relaxed);
        let focus = raises_window(&action, dragging);
        let wake = should_wake_hidden(&action, dragging)
            || matches!(action, Action::ToggleShow | Action::Toggle | Action::Stop);
        if self.tx.send(action).is_ok() {
            if focus {
                show_window_now(self.hwnd, true);
            } else if wake && unsafe { IsWindowVisible(self.hwnd as _) == 0 } {
                // Queue first. A synchronous show can itself trigger a repaint.
                self.show_no_activate();
            }
            self.ctx.request_repaint();
        }
    }
    /// Wake without stealing focus until the UI resolves the requested action.
    pub fn hotkey_pressed(&self, id: u32) {
        crate::logging::event("HOTKEY", "received");
        self.send(Action::Key(id));
    }
    pub fn show_no_activate(&self) -> bool {
        show_window_now(self.hwnd, false)
    }
    /// Shows and activates the NAV when a hidden hotkey brings it back.
    pub fn show_and_focus(&self) -> bool {
        show_window_now(self.hwnd, true)
    }
    pub fn restore(&self) -> bool {
        let visible = show_window_now(self.hwnd, true);
        if !crate::core::qa::active() {
            unsafe {
                SetForegroundWindow(self.hwnd as _);
            }
        }
        visible
    }
    pub fn is_minimized(&self) -> bool {
        unsafe { IsIconic(self.hwnd as _) != 0 }
    }
    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd as _, SW_HIDE);
        }
    }
}

/// Shows or removes the NAV taskbar button by toggling `WS_EX_APPWINDOW`.
/// Explorer only picks up the style change after a hide/show cycle, so the
/// window is briefly hidden when it is currently visible and not minimized.
pub fn set_taskbar_visible(hwnd: isize, visible: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd as _, GWL_EXSTYLE);
        let style = if visible {
            (ex | WS_EX_APPWINDOW as isize) & !(WS_EX_TOOLWINDOW as isize)
        } else {
            (ex | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize)
        };
        if style == ex {
            return;
        }
        SetWindowLongPtrW(hwnd as _, GWL_EXSTYLE, style);
        if IsWindowVisible(hwnd as _) != 0 && IsIconic(hwnd as _) == 0 {
            ShowWindow(hwnd as _, SW_HIDE);
            ShowWindowAsync(hwnd as _, SW_SHOWNOACTIVATE);
        } else {
            SetWindowPos(
                hwnd as _,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}
pub(super) struct DragSignals {
    ended: AtomicBool,
}
impl DragSignals {
    fn new() -> Self {
        Self {
            ended: AtomicBool::new(false),
        }
    }
    pub(super) fn on_message(&self, msg: u32) -> bool {
        if matches!(msg, WM_EXITSIZEMOVE | WM_CANCELMODE) {
            self.ended.store(true, Ordering::Release);
            true
        } else {
            false
        }
    }
    pub(super) fn take_ended(&self) -> bool {
        self.ended.swap(false, Ordering::AcqRel)
    }
    pub(super) fn reset(&self) {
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
    pub tray_ok: bool,
    pub tray_qa_disabled: bool,
    pub hotkey_ok: bool,
    pub hotkey_show_ok: bool,
    tray_items: Option<TrayItems>,
    tray_key: Option<TrayKey>,
}

/// Handles to the fixed tray menu items. The menu is built once at startup;
/// state changes only update text/enabled on these items.
struct TrayItems {
    header: MenuItem,
    window: MenuItem,
    video: MenuItem,
    pause: MenuItem,
}

#[derive(Clone, Copy, PartialEq)]
struct TrayKey {
    status: TrayStatus,
    icon: IconState,
    can_hide: bool,
    hidden: bool,
    recording: bool,
    paused: bool,
    saving: bool,
    lang: crate::i18n::Language,
}

const ICON_OPEN: [u8; 4] = [34, 197, 94, 255]; // #22C55E
const ICON_HIDDEN: [u8; 4] = [156, 163, 175, 255]; // #9CA3AF
const ICON_RECORDING: [u8; 4] = [239, 68, 68, 255]; // #EF4444

fn badge_color(state: IconState) -> [u8; 4] {
    match state {
        IconState::Open => ICON_OPEN,
        IconState::Hidden => ICON_HIDDEN,
        IconState::Recording => ICON_RECORDING,
    }
}

fn icon_rgba_for(state: IconState) -> Vec<u8> {
    const PX: usize = 32;
    let mut rgba = logo_rgba(PX as u32);
    let color = badge_color(state);
    for y in 0..PX as i32 {
        for x in 0..PX as i32 {
            let dx = x - 25;
            let dy = y - 25;
            let d = dx * dx + dy * dy;
            let pixel = if d <= 20 {
                color
            } else if d <= 36 {
                [255, 255, 255, 255]
            } else {
                continue;
            };
            let i = (y as usize * PX + x as usize) * 4;
            rgba[i..i + 4].copy_from_slice(&pixel);
        }
    }
    rgba
}

fn logo_rgba(px: u32) -> Vec<u8> {
    crate::platform::identity::icon_rgba(px)
}

fn icon_for(state: IconState) -> tray_icon::Icon {
    tray_icon::Icon::from_rgba(icon_rgba_for(state), 32, 32).unwrap()
}

fn tooltip_for(t: &Text, status: TrayStatus) -> &'static str {
    match status {
        TrayStatus::Ready => t.tray_ready,
        TrayStatus::Hidden => t.tray_hidden,
        TrayStatus::Recording => t.tray_recording,
        TrayStatus::Paused => t.tray_paused,
        TrayStatus::Saving => t.tray_saving,
        TrayStatus::NeedsAttention => t.tray_attention,
    }
}

fn build_menu(t: &Text) -> Result<(Menu, TrayItems), String> {
    let header = MenuItem::with_id("header", t.tray_ready, false, None);
    let sep = PredefinedMenuItem::separator();
    let window = MenuItem::with_id("window", t.hide_window, true, None);
    let photo = MenuItem::with_id("photo", t.shot, true, None);
    let video = MenuItem::with_id("video", t.record, true, None);
    let pause = MenuItem::with_id("pause", t.pause, false, None);
    let pictures = MenuItem::with_id("pictures", t.pictures, true, None);
    let videos = MenuItem::with_id("videos", t.videos, true, None);
    let settings = MenuItem::with_id("settings", t.options, true, None);
    let update = MenuItem::with_id("update", t.update, true, None);
    let exit = MenuItem::with_id("exit", t.quit_rust_shot, true, None);
    let refs: [&dyn tray_icon::menu::IsMenuItem; 11] = [
        &header, &sep, &window, &photo, &video, &pause, &pictures, &videos, &settings, &update,
        &exit,
    ];
    let menu = Menu::with_items(&refs).map_err(|e| e.to_string())?;
    Ok((
        menu,
        TrayItems {
            header,
            window,
            video,
            pause,
        },
    ))
}

#[cfg(test)]
mod tests;
include!("shell.rsinc");

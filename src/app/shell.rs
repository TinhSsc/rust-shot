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

fn apply_items(items: &TrayItems, t: &Text, key: &TrayKey) {
    items.header.set_text(tooltip_for(t, key.status));
    if key.can_hide {
        items.window.set_text(if key.hidden {
            t.show_window
        } else {
            t.hide_window
        });
        items.window.set_enabled(true);
    } else {
        items.window.set_enabled(false);
    }
    let video_text = if key.saving {
        t.saving
    } else if key.recording || key.paused {
        t.stop
    } else {
        t.record
    };
    items.video.set_text(video_text);
    items.video.set_enabled(!key.saving);
    items
        .pause
        .set_text(if key.paused { t.resume } else { t.pause });
    items
        .pause
        .set_enabled((key.recording || key.paused) && !key.saving);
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
        wake.bus.send(Action::DisplaysChanged);
    } else if msg == WM_WTSSESSION_CHANGE {
        if wp as u32 == WTS_SESSION_LOCK {
            wake.bus.send(Action::SessionLock);
        } else if wp as u32 == WTS_SESSION_UNLOCK {
            wake.bus.send(Action::SessionUnlock);
        }
    } else if msg == WM_POWERBROADCAST {
        if wp as u32 == PBT_APMSUSPEND {
            wake.bus.send(Action::SessionLock);
        } else if matches!(wp as u32, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) {
            wake.bus.send(Action::SessionUnlock);
        }
    } else if msg == WM_QUERYENDSESSION {
        wake.bus.send(Action::SessionEnding);
        return 1;
    } else if msg == WM_ENDSESSION {
        if wp != 0 {
            wake.bus.send(Action::SessionEnding);
        }
        return 0;
    } else if wake.signals.on_message(msg) {
        wake.bus.ctx.request_repaint();
    }
    windows_sys::Win32::UI::Shell::DefSubclassProc(hwnd, msg, wp, lp)
}
impl Drop for Shell {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::UI::Shell::RemoveWindowSubclass(self.bus.hwnd as _, Some(wake), 7);
            windows_sys::Win32::System::RemoteDesktop::WTSUnRegisterSessionNotification(
                self.bus.hwnd as _,
            );
        }
    }
}
fn build_tray(t: &Text) -> Option<(TrayIcon, TrayItems)> {
    let (menu, items) = match build_menu(t) {
        Ok(pair) => pair,
        Err(e) => {
            crate::logging::event("TRAY", &format!("menu failed: {e}"));
            return None;
        }
    };
    match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(icon_for(IconState::Open))
        .with_tooltip(t.tray_ready)
        .build()
    {
        Ok(tray) => {
            crate::logging::event("TRAY", "init ok");
            Some((tray, items))
        }
        Err(e) => {
            crate::logging::event("TRAY", &format!("init failed: {e}"));
            None
        }
    }
}

fn install_tray_handlers(bus: &Bus) {
    let b = bus.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        b.send(match e.id.0.as_str() {
            "window" => Action::ToggleShow,
            "pause" => Action::Toggle,
            "exit" => Action::Quit,
            "settings" => Action::Settings,
            "update" => Action::Update,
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
}

impl Shell {
    pub fn new(
        ctx: egui::Context,
        hwnd: isize,
        lang: crate::i18n::Language,
        tray_enabled: bool,
    ) -> Self {
        let t = lang.text();
        let (tx, rx) = mpsc::sync_channel(512);
        let bus = Bus {
            tx,
            ctx,
            hwnd,
            dragging: Arc::new(AtomicBool::new(false)),
        };
        let qa = crate::core::qa::active();
        let simulate_no_tray = crate::core::qa::simulated_failure("NO_TRAY");
        let simulate_no_hotkey = crate::core::qa::simulated_failure("NO_HOTKEY");
        let (tray, tray_items) = if !tray_enabled || qa || simulate_no_tray {
            let reason = if !tray_enabled {
                "disabled by setting"
            } else if simulate_no_tray {
                "init skipped: simulated NO_TRAY"
            } else {
                "init skipped: qa mode"
            };
            crate::logging::event("TRAY", reason);
            (None, None)
        } else {
            match build_tray(t) {
                Some((tray, items)) => (Some(tray), Some(items)),
                None => (None, None),
            }
        };
        let tray_qa_disabled = qa && !simulate_no_tray;
        let tray_ok = if !tray_enabled || simulate_no_tray {
            false
        } else if qa {
            true
        } else {
            tray.is_some()
        };
        if !qa {
            install_tray_handlers(&bus);
        }
        let registry = if qa || simulate_no_hotkey {
            Registry::disabled()
        } else {
            Registry::new().unwrap_or_else(|_| Registry::disabled())
        };
        let hotkey_ok = if simulate_no_hotkey {
            false
        } else if qa {
            true
        } else {
            registry.available()
        };
        if !qa && hotkey_ok {
            let b = bus.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state == HotKeyState::Pressed {
                    b.hotkey_pressed(event.id)
                }
            }));
        }
        let b = bus.clone();
        crate::platform::hotkey_override::set_handler(move |id| b.send(Self::action_for(id)));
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
            if !qa {
                windows_sys::Win32::System::RemoteDesktop::WTSRegisterSessionNotification(
                    hwnd as _,
                    windows_sys::Win32::System::RemoteDesktop::NOTIFY_FOR_THIS_SESSION,
                );
            }
        }
        Self {
            wake: state,
            bus,
            rx,
            tray,
            registry,
            errors: Default::default(),
            tray_ok,
            tray_qa_disabled,
            hotkey_ok,
            hotkey_show_ok: hotkey_ok,
            tray_items,
            tray_key: Some(TrayKey {
                status: TrayStatus::Ready,
                icon: IconState::Open,
                can_hide: tray_ok,
                hidden: false,
                recording: false,
                paused: false,
                saving: false,
                lang,
            }),
        }
    }
    /// Creates or drops the tray icon to match the `Hiển thị biểu tượng` setting.
    /// Returns whether the tray is currently available for restoring the UI.
    pub fn sync_tray_enabled(&mut self, enabled: bool, t: &Text) -> bool {
        let qa = crate::core::qa::active();
        let simulate_no_tray = crate::core::qa::simulated_failure("NO_TRAY");
        if !enabled {
            if self.tray.is_some() {
                crate::logging::event("TRAY", "disabled by setting");
            }
            self.tray = None;
            self.tray_items = None;
            self.tray_key = None;
            self.tray_ok = false;
            return false;
        }
        if simulate_no_tray {
            self.tray_ok = false;
            return false;
        }
        if qa {
            self.tray_ok = true;
            return true;
        }
        if self.tray.is_some() {
            self.tray_ok = true;
            return true;
        }
        match build_tray(t) {
            Some((tray, items)) => {
                self.tray = Some(tray);
                self.tray_items = Some(items);
                self.tray_key = None;
                self.tray_ok = true;
            }
            None => {
                self.tray_ok = false;
            }
        }
        self.tray_ok
    }
    pub(crate) fn take_drag_ended(&self) -> bool {
        self.wake.signals.take_ended()
    }
    pub(crate) fn reset_drag_signals(&self) {
        self.wake.signals.reset();
    }
    pub fn action_for(id: Id) -> Action {
        match id {
            Id::Shot => Action::HotkeyOpen(Mode::Photo),
            Id::Record => Action::HotkeyVideoKey,
            Id::Pause => Action::Toggle,
            Id::Stop => Action::Stop,
            Id::Show => Action::Show,
            Id::AddSession => Action::AddSession,
            Id::ToggleShow => Action::ToggleShow,
            Id::Collapse => Action::Collapse,
            Id::Expand => Action::Expand,
        }
    }
    pub fn resolve(&self, id: u32) -> Option<Action> {
        Some(Self::action_for(self.registry.action(id)?))
    }
    pub fn bind(&mut self, p: &crate::settings::preferences::Preferences) {
        self.registry.sync(&p.shortcuts);
        self.errors = self.registry.errors();
        self.refresh_show_hotkey(p);
    }
    fn refresh_show_hotkey(&mut self, p: &crate::settings::preferences::Preferences) {
        let ok = |id: Id| {
            self.hotkey_ok
                && p.shortcuts.get(id).enabled
                && p.shortcuts.binding(id).is_some()
                && self.errors[id.index()].is_none()
        };
        self.hotkey_show_ok = ok(Id::Show) || ok(Id::ToggleShow);
    }
    pub fn apply(&mut self, before: &Shortcuts, after: &Shortcuts) -> Result<(), Failure> {
        let result = self.registry.apply(before, after);
        self.errors = self.registry.errors();
        let ok = |id: Id| {
            self.hotkey_ok
                && after.get(id).enabled
                && after.binding(id).is_some()
                && self.errors[id.index()].is_none()
        };
        self.hotkey_show_ok = ok(Id::Show) || ok(Id::ToggleShow);
        result
    }
    #[allow(clippy::too_many_arguments)]
    pub fn sync(
        &mut self,
        lang: crate::i18n::Language,
        status: Option<crate::core::clock::Snapshot>,
        tray_status: TrayStatus,
        icon: IconState,
        can_hide: bool,
        hidden: bool,
    ) {
        let t = lang.text();
        let recording = status.is_some();
        let paused = status.is_some_and(|s| s.paused);
        let saving = status.is_some_and(|s| s.stopped);
        let key = TrayKey {
            status: tray_status,
            icon,
            can_hide,
            hidden,
            recording,
            paused,
            saving,
            lang,
        };
        if self.tray_key == Some(key) {
            return;
        }
        let prev = self.tray_key;
        self.tray_key = Some(key);
        if let Some(tray) = &self.tray {
            if prev.map(|p| p.icon) != Some(icon) {
                if let Err(e) = tray.set_icon(Some(icon_for(icon))) {
                    crate::logging::event("TRAY", &format!("set_icon failed: {e}"));
                }
            }
            if prev.map(|p| p.status) != Some(tray_status) {
                if let Err(e) = tray.set_tooltip(Some(tooltip_for(t, tray_status))) {
                    crate::logging::event("TRAY", &format!("set_tooltip failed: {e}"));
                }
            }
        }
        if let Some(items) = &self.tray_items {
            apply_items(items, t, &key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_icon_open_keeps_brand_logo_and_adds_green_badge() {
        const PX: usize = 32;
        let logo = logo_rgba(PX as u32);
        let open = icon_rgba_for(IconState::Open);
        assert_eq!(open.len(), logo.len(), "icon size must match logo raster");
        let center = (16 * PX + 16) * 4;
        assert_eq!(&open[center..center + 4], &logo[center..center + 4]);
        let badge = (25 * PX + 25) * 4;
        assert_eq!(&open[badge..badge + 4], &[34, 197, 94, 255]);
    }

    #[test]
    fn tray_icon_logo_fills_the_whole_tile() {
        const PX: usize = 32;
        let logo = logo_rgba(PX as u32);
        let opaque = logo.chunks_exact(4).filter(|pixel| pixel[3] > 200).count();
        assert!(
            opaque > 700,
            "logo raster is cropped to a corner: only {opaque} of {} pixels are opaque",
            PX * PX
        );
        let top = (4 * PX + 16) * 4;
        assert!(logo[top + 3] > 200, "top edge must be filled");
        assert!(
            logo[top] > 230 && logo[top + 1] > 90 && logo[top + 2] < 80,
            "top edge must keep the orange logo gradient"
        );
    }

    #[test]
    fn tray_icon_state_keeps_brand_logo_and_adds_badge() {
        const PX: usize = 32;
        let idle = logo_rgba(PX as u32);
        let recording = icon_rgba_for(IconState::Recording);
        let hidden = icon_rgba_for(IconState::Hidden);
        assert_ne!(recording, idle);
        let center = (16 * PX + 16) * 4;
        assert_eq!(&recording[center..center + 4], &idle[center..center + 4]);
        let badge = (25 * PX + 25) * 4;
        assert_eq!(&recording[badge..badge + 4], &[239, 68, 68, 255]);
        assert_eq!(&hidden[badge..badge + 4], &[156, 163, 175, 255]);
    }

    #[test]
    fn tray_badge_colors_follow_three_icon_states() {
        let badge = |state| {
            let rgba = icon_rgba_for(state);
            let i = (25 * 32 + 25) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        };
        assert_eq!(badge(IconState::Open), [34, 197, 94, 255]);
        assert_eq!(badge(IconState::Hidden), [156, 163, 175, 255]);
        assert_eq!(badge(IconState::Recording), [239, 68, 68, 255]);
    }

    #[test]
    fn tray_tooltips_use_rust_shot_prefix_in_both_languages() {
        for lang in [crate::i18n::Language::Vi, crate::i18n::Language::En] {
            let t = lang.text();
            for status in [
                TrayStatus::Ready,
                TrayStatus::Hidden,
                TrayStatus::Recording,
                TrayStatus::Paused,
                TrayStatus::Saving,
                TrayStatus::NeedsAttention,
            ] {
                let tip = tooltip_for(t, status);
                assert!(tip.starts_with("Rust Shot — "), "{tip}");
            }
        }
    }

    #[test]
    fn tray_menu_has_fixed_items_and_no_dynamic_hide_show() {
        let t = crate::i18n::Language::Vi.text();
        let (menu, _items) = build_menu(t).unwrap();
        let ids: Vec<String> = menu.items().iter().map(|i| i.id().0.clone()).collect();
        assert!(ids.contains(&"window".to_string()));
        assert!(ids.contains(&"video".to_string()));
        assert!(ids.contains(&"pause".to_string()));
        assert!(!ids.contains(&"hide".to_string()));
        assert!(!ids.contains(&"show".to_string()));
    }

    #[test]
    fn tray_items_update_text_and_enabled_in_place() {
        let t = crate::i18n::Language::Vi.text();
        let (_menu, items) = build_menu(t).unwrap();
        let key = TrayKey {
            status: TrayStatus::Recording,
            icon: IconState::Recording,
            can_hide: true,
            hidden: true,
            recording: true,
            paused: false,
            saving: false,
            lang: crate::i18n::Language::Vi,
        };
        apply_items(&items, t, &key);
        assert_eq!(items.header.text(), t.tray_recording);
        assert_eq!(items.window.text(), t.show_window);
        assert_eq!(items.video.text(), t.stop);
        assert!(items.video.is_enabled());
        assert_eq!(items.pause.text(), t.pause);
        assert!(items.pause.is_enabled());
        let key = TrayKey {
            status: TrayStatus::Saving,
            icon: IconState::Open,
            can_hide: true,
            hidden: false,
            recording: false,
            paused: false,
            saving: true,
            lang: crate::i18n::Language::Vi,
        };
        apply_items(&items, t, &key);
        assert_eq!(items.window.text(), t.hide_window);
        assert_eq!(items.video.text(), t.saving);
        assert!(!items.video.is_enabled());
        assert_eq!(items.pause.text(), t.pause);
        assert!(!items.pause.is_enabled());
    }

    #[test]
    fn focus_raise_only_happens_for_explicit_user_actions() {
        assert!(focuses(&Action::Show));
        assert!(focuses(&Action::Open(crate::Mode::Photo)));
        assert!(focuses(&Action::HotkeyOpen(crate::Mode::Photo)));
        assert!(focuses(&Action::Settings));
        assert!(focuses(&Action::Update));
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
    fn window_raise_is_skipped_while_nav_is_dragging() {
        assert!(raises_window(&Action::Open(crate::Mode::Photo), false));
        assert!(!raises_window(&Action::Open(crate::Mode::Photo), true));
        assert!(!raises_window(&Action::Show, true));
        assert!(!raises_window(
            &Action::Captured(1, crate::Region::default()),
            false
        ));
    }

    #[test]
    fn drag_signals_only_end_on_move_loop_exit() {
        let s = DragSignals::new();
        assert!(!s.on_message(WM_MOUSEMOVE));
        assert!(!s.take_ended());
        assert!(!s.on_message(WM_MOVE));
        assert!(!s.on_message(WM_WINDOWPOSCHANGED));
        assert!(!s.take_ended());
        assert!(s.on_message(WM_EXITSIZEMOVE));
        assert!(s.take_ended());
        assert!(!s.take_ended());
        s.reset();
        assert!(!s.on_message(WM_MOVE));
        assert!(s.on_message(WM_CANCELMODE));
        assert!(s.take_ended());
        s.reset();
        assert!(!s.take_ended());
    }
}

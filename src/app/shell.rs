use crate::app::lifecycle::TrayStatus;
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
        Arc,
    },
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub enum Action {
    Show,
    Hide,
    ToggleShow,
    Collapse,
    Expand,
    AddSession,
    Upgrade,
    Open(Mode),
    VideoKey,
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
    Error(String),
}
#[derive(Clone)]
pub struct Bus {
    tx: Sender<Action>,
    ctx: egui::Context,
    pub hwnd: isize,
    pub dragging: Arc<AtomicBool>,
}
fn focuses(action: &Action) -> bool {
    matches!(
        action,
        Action::Show | Action::Open(_) | Action::Settings | Action::Update | Action::Quit
    )
}
fn raises_window(action: &Action, dragging: bool) -> bool {
    focuses(action) && !dragging
}
impl Bus {
    pub fn send(&self, action: Action) {
        let focus = raises_window(&action, self.dragging.load(Ordering::Relaxed));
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
    pub hotkey_ok: bool,
    pub hotkey_show_ok: bool,
    tray_key: Option<TrayKey>,
}

#[derive(Clone, Copy, PartialEq)]
struct TrayKey {
    status: TrayStatus,
    can_hide: bool,
    hidden: bool,
    recording: bool,
    paused: bool,
    saving: bool,
    lang: crate::i18n::Language,
}

#[cfg(test)]
fn icon_rgba(active: bool, paused: bool) -> Vec<u8> {
    let status = if paused {
        TrayStatus::Paused
    } else if active {
        TrayStatus::Recording
    } else {
        TrayStatus::Ready
    };
    icon_rgba_for(status)
}

fn badge_color(status: TrayStatus) -> Option<[u8; 4]> {
    match status {
        TrayStatus::Recording => Some([245, 60, 68, 255]),
        TrayStatus::Paused => Some([245, 166, 20, 255]),
        TrayStatus::Saving => Some([34, 181, 115, 255]),
        TrayStatus::NeedsAttention => Some([153, 27, 27, 255]),
        TrayStatus::Hidden => Some([120, 120, 120, 255]),
        TrayStatus::Ready => None,
    }
}

fn icon_rgba_for(status: TrayStatus) -> Vec<u8> {
    const PX: usize = 32;
    let mut rgba = logo_rgba(PX as u32);
    if let Some(state) = badge_color(status) {
        for y in 0..PX as i32 {
            for x in 0..PX as i32 {
                let dx = x - 25;
                let dy = y - 25;
                let d = dx * dx + dy * dy;
                let pixel = if d <= 20 {
                    state
                } else if d <= 36 {
                    [255, 255, 255, 255]
                } else {
                    continue;
                };
                let i = (y as usize * PX + x as usize) * 4;
                rgba[i..i + 4].copy_from_slice(&pixel);
            }
        }
    }
    rgba
}

fn logo_rgba(px: u32) -> Vec<u8> {
    crate::platform::identity::icon_rgba(px)
}

fn icon_for(status: TrayStatus) -> tray_icon::Icon {
    tray_icon::Icon::from_rgba(icon_rgba_for(status), 32, 32).unwrap()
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

fn build_menu(
    t: &Text,
    status: TrayStatus,
    can_hide: bool,
    hidden: bool,
    recording: bool,
    paused: bool,
    saving: bool,
) -> Option<Menu> {
    let header = MenuItem::with_id("header", tooltip_for(t, status), false, None);
    let sep = PredefinedMenuItem::separator();
    let window_item = can_hide.then(|| {
        if hidden {
            MenuItem::with_id("show", t.show_window, true, None)
        } else {
            MenuItem::with_id("hide", t.hide_window, true, None)
        }
    });
    let photo = MenuItem::with_id("photo", t.shot, true, None);
    let video_text = if saving {
        t.saving
    } else if recording || paused {
        t.stop
    } else {
        t.record
    };
    let video = MenuItem::with_id("video", video_text, !saving, None);
    let pause = (recording || paused).then(|| {
        MenuItem::with_id(
            "pause",
            if paused { t.resume } else { t.pause },
            !saving,
            None,
        )
    });
    let pictures = MenuItem::with_id("pictures", t.pictures, true, None);
    let videos = MenuItem::with_id("videos", t.videos, true, None);
    let settings = MenuItem::with_id("settings", t.options, true, None);
    let update = MenuItem::with_id("update", t.update, true, None);
    let exit = MenuItem::with_id("exit", t.quit_rust_shot, true, None);
    let mut refs: Vec<&dyn tray_icon::menu::IsMenuItem> = vec![&header, &sep];
    if let Some(item) = &window_item {
        refs.push(item);
    }
    refs.push(&photo);
    refs.push(&video);
    if let Some(item) = &pause {
        refs.push(item);
    }
    refs.extend([
        &pictures as &dyn tray_icon::menu::IsMenuItem,
        &videos,
        &settings,
        &update,
        &exit,
    ]);
    Menu::with_items(&refs).ok()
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
impl Shell {
    pub fn new(ctx: egui::Context, hwnd: isize, t: &'static Text) -> Self {
        let (tx, rx) = mpsc::channel();
        let bus = Bus {
            tx,
            ctx,
            hwnd,
            dragging: Arc::new(AtomicBool::new(false)),
        };
        let qa = crate::core::qa::active();
        let simulate_no_tray = crate::core::qa::simulated_failure("NO_TRAY");
        let simulate_no_hotkey = crate::core::qa::simulated_failure("NO_HOTKEY");
        let tray = if qa || simulate_no_tray {
            None
        } else {
            let menu = build_menu(t, TrayStatus::Ready, true, false, false, false, false);
            let built = menu.and_then(|menu| {
                TrayIconBuilder::new()
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false)
                    .with_icon(icon_for(TrayStatus::Ready))
                    .with_tooltip(t.tray_ready)
                    .build()
                    .ok()
            });
            if built.is_some() {
                let b = bus.clone();
                MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                    b.send(match e.id.0.as_str() {
                        "hide" => Action::Hide,
                        "show" => Action::Show,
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
            built
        };
        let tray_ok = if simulate_no_tray {
            false
        } else if qa {
            true
        } else {
            tray.is_some()
        };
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
            hotkey_ok,
            hotkey_show_ok: hotkey_ok,
            tray_key: None,
        }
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
        can_hide: bool,
        hidden: bool,
    ) {
        let t = lang.text();
        let recording = status.is_some();
        let paused = status.is_some_and(|s| s.paused);
        let saving = status.is_some_and(|s| s.stopped);
        let key = TrayKey {
            status: tray_status,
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
        self.tray_key = Some(key);
        if let Some(tray) = &self.tray {
            let _ = tray.set_icon(Some(icon_for(tray_status)));
            let _ = tray.set_tooltip(Some(tooltip_for(t, tray_status)));
            if let Some(menu) =
                build_menu(t, tray_status, can_hide, hidden, recording, paused, saving)
            {
                tray.set_menu(Some(Box::new(menu)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_icon_idle_matches_brand_logo() {
        let expected = logo_rgba(32);
        let actual = icon_rgba(false, false);
        assert_eq!(
            actual.len(),
            expected.len(),
            "icon size must match logo raster"
        );
        assert_eq!(
            actual, expected,
            "idle tray icon must render assets/rust-shot-v2.svg"
        );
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
        let active = icon_rgba(true, false);
        let paused = icon_rgba(true, true);
        assert_ne!(active, idle);
        let center = (16 * PX + 16) * 4;
        assert_eq!(&active[center..center + 4], &idle[center..center + 4]);
        let badge = (25 * PX + 25) * 4;
        assert_eq!(&active[badge..badge + 4], &[245, 60, 68, 255]);
        assert_eq!(&paused[badge..badge + 4], &[245, 166, 20, 255]);
    }

    #[test]
    fn tray_badge_colors_follow_status_table() {
        let badge = |status| {
            let rgba = icon_rgba_for(status);
            let i = (25 * 32 + 25) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        };
        assert_eq!(badge(TrayStatus::Recording), [245, 60, 68, 255]);
        assert_eq!(badge(TrayStatus::Paused), [245, 166, 20, 255]);
        assert_eq!(badge(TrayStatus::Saving), [34, 181, 115, 255]);
        assert_eq!(badge(TrayStatus::NeedsAttention), [153, 27, 27, 255]);
        assert_eq!(badge(TrayStatus::Hidden), [120, 120, 120, 255]);
        assert_eq!(icon_rgba_for(TrayStatus::Ready), logo_rgba(32));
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
    fn tray_menu_hides_or_shows_only_one_window_item() {
        let t = crate::i18n::Language::Vi.text();
        let visible = build_menu(t, TrayStatus::Ready, true, false, false, false, false).unwrap();
        let ids: Vec<String> = visible.items().iter().map(|i| i.id().0.clone()).collect();
        assert!(ids.contains(&"hide".to_string()));
        assert!(!ids.contains(&"show".to_string()));
        assert!(!ids.contains(&"pause".to_string()));
        let hidden = build_menu(t, TrayStatus::Recording, true, true, true, false, false).unwrap();
        let ids: Vec<String> = hidden.items().iter().map(|i| i.id().0.clone()).collect();
        assert!(ids.contains(&"show".to_string()));
        assert!(!ids.contains(&"hide".to_string()));
        assert!(ids.contains(&"pause".to_string()));
        assert!(ids.contains(&"video".to_string()));
    }

    #[test]
    fn tray_menu_omits_hide_when_no_way_back() {
        let t = crate::i18n::Language::Vi.text();
        let menu = build_menu(t, TrayStatus::Ready, false, false, false, false, false).unwrap();
        let ids: Vec<String> = menu.items().iter().map(|i| i.id().0.clone()).collect();
        assert!(!ids.contains(&"hide".to_string()));
        assert!(!ids.contains(&"show".to_string()));
    }

    #[test]
    fn focus_raise_only_happens_for_explicit_user_actions() {
        assert!(focuses(&Action::Show));
        assert!(focuses(&Action::Open(crate::Mode::Photo)));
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

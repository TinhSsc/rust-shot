use crate::core::shortcuts::{Binding, Id};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSG,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

type Handler = Arc<dyn Fn(Id) + Send + Sync>;

static OVERRIDES: OnceLock<Mutex<Vec<(Id, Binding)>>> = OnceLock::new();
static HANDLER: OnceLock<Mutex<Option<Handler>>> = OnceLock::new();
static TX: OnceLock<Sender<Id>> = OnceLock::new();
static STARTED: AtomicBool = AtomicBool::new(false);
static LAST_VK: AtomicU16 = AtomicU16::new(0);
static SUPPRESS_WIN_UP: AtomicBool = AtomicBool::new(false);

fn overrides_slot() -> &'static Mutex<Vec<(Id, Binding)>> {
    OVERRIDES.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn set_handler(handler: impl Fn(Id) + Send + Sync + 'static) {
    let slot = HANDLER.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(Arc::new(handler));
    }
}

pub fn set_overrides(list: Vec<(Id, Binding)>) {
    if let Ok(mut guard) = overrides_slot().lock() {
        *guard = list;
    }
    if overrides_slot().lock().map_or(false, |g| !g.is_empty()) {
        start();
    }
}

fn start() {
    if cfg!(test) || crate::core::qa::active() {
        return;
    }
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let (tx, rx) = channel::<Id>();
    let _ = TX.set(tx);
    std::thread::spawn(move || {
        while let Ok(id) = rx.recv() {
            let handler = HANDLER
                .get()
                .and_then(|slot| slot.lock().ok().and_then(|g| g.clone()));
            if let Some(handler) = handler {
                handler(id);
            }
        }
    });
    std::thread::spawn(|| unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0);
        if hook.is_null() {
            crate::logging::event("HOTKEY", "override hook failed");
            return;
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
        UnhookWindowsHookEx(hook);
    });
}

fn matched(vk: u16) -> Option<Id> {
    let mods = crate::platform::keys::mods();
    let guard = overrides_slot().lock().ok()?;
    for (id, binding) in guard.iter() {
        if crate::core::shortcuts::to_vk(binding.key) == Some(vk) && binding.mods == mods {
            return Some(*id);
        }
    }
    None
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let vk = info.vkCode as u16;
        let msg = wparam as u32;
        let is_win = vk == 0x5B || vk == 0x5C;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            if let Some(id) = matched(vk) {
                if LAST_VK.swap(vk, Ordering::SeqCst) != vk {
                    if let Some(tx) = TX.get() {
                        let _ = tx.send(id);
                    }
                }
                if is_win {
                    SUPPRESS_WIN_UP.store(true, Ordering::SeqCst);
                }
                return 1;
            }
        } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
            if LAST_VK.load(Ordering::SeqCst) == vk {
                LAST_VK.store(0, Ordering::SeqCst);
                if matched(vk).is_some() {
                    return 1;
                }
            }
            if is_win && SUPPRESS_WIN_UP.swap(false, Ordering::SeqCst) {
                return 1;
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

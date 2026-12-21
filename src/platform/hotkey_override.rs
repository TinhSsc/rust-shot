use crate::core::shortcuts::{Binding, Id};
use std::sync::atomic::{AtomicBool, Ordering};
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
static HELD: OnceLock<Mutex<[bool; 256]>> = OnceLock::new();
static SUPPRESS_WIN_UP: AtomicBool = AtomicBool::new(false);

fn overrides_slot() -> &'static Mutex<Vec<(Id, Binding)>> {
    OVERRIDES.get_or_init(|| Mutex::new(Vec::new()))
}

fn held_slot() -> &'static Mutex<[bool; 256]> {
    HELD.get_or_init(|| Mutex::new([false; 256]))
}

fn matches(binding: Binding, vk: u16, mods: crate::core::shortcuts::Mods) -> bool {
    crate::core::shortcuts::to_vk(binding.key) == Some(vk) && binding.mods == mods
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
    if overrides_slot().lock().is_ok_and(|g| !g.is_empty()) {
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
    guard
        .iter()
        .find(|(_, binding)| matches(*binding, vk, mods))
        .map(|(id, _)| *id)
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let vk = info.vkCode as u16;
        let msg = wparam as u32;
        let is_win = vk == 0x5B || vk == 0x5C;
        let idx = usize::from(vk as u8);
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            if let Some(id) = matched(vk) {
                let mut held = held_slot().lock().unwrap_or_else(|e| e.into_inner());
                if !held[idx] {
                    held[idx] = true;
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
            let was_held = {
                let mut held = held_slot().lock().unwrap_or_else(|e| e.into_inner());
                std::mem::take(&mut held[idx])
            };
            if was_held {
                return 1;
            }
            if is_win && SUPPRESS_WIN_UP.swap(false, Ordering::SeqCst) {
                return 1;
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shortcuts::{Mods, ALT, CTRL, SHIFT};

    fn binding(text: &str) -> Binding {
        Binding::parse(text).unwrap()
    }

    fn mods(bits: &[u8]) -> Mods {
        let mut m = Mods::default();
        for bit in bits {
            m.insert(*bit);
        }
        m
    }

    #[test]
    fn matches_requires_exact_key_and_modifiers() {
        let b = binding("ctrl+shift+d");
        assert!(matches(b, 0x44, mods(&[CTRL, SHIFT])));
        assert!(!matches(b, 0x44, mods(&[CTRL])), "missing modifier");
        assert!(
            !matches(b, 0x44, mods(&[CTRL, SHIFT, ALT])),
            "extra modifier must not match"
        );
        assert!(!matches(b, 0x5A, mods(&[CTRL, SHIFT])), "wrong key");
    }
}

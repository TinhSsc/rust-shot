use crate::core::shortcuts::{Mods, ALT, CTRL, SHIFT, WIN};
use eframe::egui::{Key, Modifiers};
use global_hotkey::hotkey::Code;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

fn down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) & 0x8000u16 as i16 != 0 }
}

pub fn mods() -> Mods {
    let mut m = Mods::default();
    if down(0x11) {
        m.insert(CTRL);
    }
    if down(0x12) {
        m.insert(ALT);
    }
    if down(0x10) {
        m.insert(SHIFT);
    }
    if down(0x5B) || down(0x5C) {
        m.insert(WIN);
    }
    m
}

pub fn mods_from(m: &Modifiers) -> Mods {
    let mut out = Mods::default();
    if m.ctrl {
        out.insert(CTRL);
    }
    if m.alt {
        out.insert(ALT);
    }
    if m.shift {
        out.insert(SHIFT);
    }
    out
}

pub fn from_egui(key: Key) -> Option<Code> {
    use Key::*;
    Some(match key {
        A => Code::KeyA,
        B => Code::KeyB,
        C => Code::KeyC,
        D => Code::KeyD,
        E => Code::KeyE,
        F => Code::KeyF,
        G => Code::KeyG,
        H => Code::KeyH,
        I => Code::KeyI,
        J => Code::KeyJ,
        K => Code::KeyK,
        L => Code::KeyL,
        M => Code::KeyM,
        N => Code::KeyN,
        O => Code::KeyO,
        P => Code::KeyP,
        Q => Code::KeyQ,
        R => Code::KeyR,
        S => Code::KeyS,
        T => Code::KeyT,
        U => Code::KeyU,
        V => Code::KeyV,
        W => Code::KeyW,
        X => Code::KeyX,
        Y => Code::KeyY,
        Z => Code::KeyZ,
        Num0 => Code::Digit0,
        Num1 => Code::Digit1,
        Num2 => Code::Digit2,
        Num3 => Code::Digit3,
        Num4 => Code::Digit4,
        Num5 => Code::Digit5,
        Num6 => Code::Digit6,
        Num7 => Code::Digit7,
        Num8 => Code::Digit8,
        Num9 => Code::Digit9,
        F1 => Code::F1,
        F2 => Code::F2,
        F3 => Code::F3,
        F4 => Code::F4,
        F5 => Code::F5,
        F6 => Code::F6,
        F7 => Code::F7,
        F8 => Code::F8,
        F9 => Code::F9,
        F10 => Code::F10,
        F11 => Code::F11,
        F12 => Code::F12,
        F13 => Code::F13,
        F14 => Code::F14,
        F15 => Code::F15,
        F16 => Code::F16,
        F17 => Code::F17,
        F18 => Code::F18,
        F19 => Code::F19,
        F20 => Code::F20,
        F21 => Code::F21,
        F22 => Code::F22,
        F23 => Code::F23,
        F24 => Code::F24,
        ArrowDown => Code::ArrowDown,
        ArrowLeft => Code::ArrowLeft,
        ArrowRight => Code::ArrowRight,
        ArrowUp => Code::ArrowUp,
        Escape => Code::Escape,
        Tab => Code::Tab,
        Backspace => Code::Backspace,
        Enter => Code::Enter,
        Space => Code::Space,
        Insert => Code::Insert,
        Delete => Code::Delete,
        Home => Code::Home,
        End => Code::End,
        PageUp => Code::PageUp,
        PageDown => Code::PageDown,
        _ => return punctuation(key),
    })
}

fn punctuation(key: Key) -> Option<Code> {
    use Key::*;
    Some(match key {
        Colon => Code::Semicolon,
        Comma => Code::Comma,
        Backslash => Code::Backslash,
        Slash => Code::Slash,
        Pipe => Code::Backslash,
        Questionmark => Code::Slash,
        Exclamationmark => Code::Digit1,
        OpenBracket => Code::BracketLeft,
        CloseBracket => Code::BracketRight,
        OpenCurlyBracket => Code::BracketLeft,
        CloseCurlyBracket => Code::BracketRight,
        Backtick => Code::Backquote,
        Minus => Code::Minus,
        Period => Code::Period,
        Plus | Equals => Code::Equal,
        Semicolon => Code::Semicolon,
        Quote => Code::Quote,
        _ => return None,
    })
}

pub fn numpad_vk(key: Key) -> Option<u16> {
    Some(match key {
        Key::Num0 => 0x60,
        Key::Num1 => 0x61,
        Key::Num2 => 0x62,
        Key::Num3 => 0x63,
        Key::Num4 => 0x64,
        Key::Num5 => 0x65,
        Key::Num6 => 0x66,
        Key::Num7 => 0x67,
        Key::Num8 => 0x68,
        Key::Num9 => 0x69,
        _ => return None,
    })
}

pub fn numpad_override(key: Key) -> Option<Code> {
    let vk = numpad_vk(key)?;
    if !down(vk) {
        return None;
    }
    use Key::*;
    Some(match key {
        Num0 => Code::Numpad0,
        Num1 => Code::Numpad1,
        Num2 => Code::Numpad2,
        Num3 => Code::Numpad3,
        Num4 => Code::Numpad4,
        Num5 => Code::Numpad5,
        Num6 => Code::Numpad6,
        Num7 => Code::Numpad7,
        Num8 => Code::Numpad8,
        Num9 => Code::Numpad9,
        _ => return None,
    })
}

pub struct Keys {
    down: Vec<bool>,
}

impl Keys {
    pub fn start() -> Self {
        let mut keys = Self {
            down: vec![false; 256],
        };
        keys.snapshot();
        keys
    }

    fn snapshot(&mut self) {
        for (vk, slot) in self.down.iter_mut().enumerate() {
            *slot = down(vk as u16);
        }
    }

    pub fn pressed(&mut self) -> Vec<u16> {
        let mut out = Vec::new();
        for vk in 1..self.down.len() {
            let now = down(vk as u16);
            if now && !self.down[vk] {
                out.push(vk as u16);
            }
            self.down[vk] = now;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numpad_vk_maps_egui_digits_and_punctuation_has_codes() {
        assert_eq!(numpad_vk(Key::Num0), Some(0x60));
        assert_eq!(numpad_vk(Key::Num7), Some(0x67));
        assert_eq!(numpad_vk(Key::Num9), Some(0x69));
        assert_eq!(numpad_vk(Key::A), None);
        assert_eq!(from_egui(Key::OpenBracket), Some(Code::BracketLeft));
        assert_eq!(from_egui(Key::Backtick), Some(Code::Backquote));
    }
}

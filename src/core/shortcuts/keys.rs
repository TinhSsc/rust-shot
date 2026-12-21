use super::*;
use global_hotkey::hotkey::Code;
use std::sync::OnceLock;

pub struct KeyDef {
    pub code: Code,
    pub token: &'static str,
    pub label: &'static str,
}

fn keys() -> &'static Vec<KeyDef> {
    static KEYS: OnceLock<Vec<KeyDef>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut out = Vec::new();
        push_letters(&mut out);
        push_digits(&mut out);
        push_functions(&mut out);
        push_numpad(&mut out);
        for &(code, token, label) in rules::EXTRA_KEYS {
            out.push(KeyDef { code, token, label });
        }
        out
    })
}

fn push_letters(out: &mut Vec<KeyDef>) {
    let letters = [
        Code::KeyA,
        Code::KeyB,
        Code::KeyC,
        Code::KeyD,
        Code::KeyE,
        Code::KeyF,
        Code::KeyG,
        Code::KeyH,
        Code::KeyI,
        Code::KeyJ,
        Code::KeyK,
        Code::KeyL,
        Code::KeyM,
        Code::KeyN,
        Code::KeyO,
        Code::KeyP,
        Code::KeyQ,
        Code::KeyR,
        Code::KeyS,
        Code::KeyT,
        Code::KeyU,
        Code::KeyV,
        Code::KeyW,
        Code::KeyX,
        Code::KeyY,
        Code::KeyZ,
    ];
    let letter_tokens = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z",
    ];
    for (i, code) in letters.into_iter().enumerate() {
        out.push(KeyDef {
            code,
            token: letter_tokens[i],
            label: letter_tokens[i].to_uppercase().leak(),
        });
    }
}

fn push_digits(out: &mut Vec<KeyDef>) {
    let digits = [
        Code::Digit0,
        Code::Digit1,
        Code::Digit2,
        Code::Digit3,
        Code::Digit4,
        Code::Digit5,
        Code::Digit6,
        Code::Digit7,
        Code::Digit8,
        Code::Digit9,
    ];
    let digit_tokens = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    for (i, code) in digits.into_iter().enumerate() {
        out.push(KeyDef {
            code,
            token: digit_tokens[i],
            label: digit_tokens[i],
        });
    }
}

fn push_functions(out: &mut Vec<KeyDef>) {
    let functions = [
        Code::F1,
        Code::F2,
        Code::F3,
        Code::F4,
        Code::F5,
        Code::F6,
        Code::F7,
        Code::F8,
        Code::F9,
        Code::F10,
        Code::F11,
        Code::F12,
        Code::F13,
        Code::F14,
        Code::F15,
        Code::F16,
        Code::F17,
        Code::F18,
        Code::F19,
        Code::F20,
        Code::F21,
        Code::F22,
        Code::F23,
        Code::F24,
    ];
    let function_tokens = [
        "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12", "f13", "f14",
        "f15", "f16", "f17", "f18", "f19", "f20", "f21", "f22", "f23", "f24",
    ];
    for (i, code) in functions.into_iter().enumerate() {
        let token = function_tokens[i];
        out.push(KeyDef {
            code,
            token,
            label: token.to_uppercase().leak(),
        });
    }
}

fn push_numpad(out: &mut Vec<KeyDef>) {
    let numpad = [
        Code::Numpad0,
        Code::Numpad1,
        Code::Numpad2,
        Code::Numpad3,
        Code::Numpad4,
        Code::Numpad5,
        Code::Numpad6,
        Code::Numpad7,
        Code::Numpad8,
        Code::Numpad9,
    ];
    let numpad_tokens = [
        "numpad0", "numpad1", "numpad2", "numpad3", "numpad4", "numpad5", "numpad6", "numpad7",
        "numpad8", "numpad9",
    ];
    for (i, code) in numpad.into_iter().enumerate() {
        let token = numpad_tokens[i];
        out.push(KeyDef {
            code,
            token,
            label: format!("Num {}", &token[6..]).leak(),
        });
    }
}

pub fn key_def(code: Code) -> Option<&'static KeyDef> {
    keys().iter().find(|k| k.code == code)
}

pub fn key_by_token(token: &str) -> Option<&'static KeyDef> {
    keys().iter().find(|k| k.token == token)
}

pub fn key_label(code: Code) -> String {
    key_def(code).map_or_else(|| code.to_string(), |k| k.label.to_owned())
}

pub fn from_vk(vk: u16) -> Option<Code> {
    let code = match vk {
        0x30..=0x39 => vk_digit(vk),
        0x41..=0x5A => vk_letter(vk),
        0x70..=0x87 => vk_function(vk),
        0x60..=0x69 => vk_numpad(vk),
        0x08 => Code::Backspace,
        0x09 => Code::Tab,
        0x0D => Code::Enter,
        0x1B => Code::Escape,
        0x20 => Code::Space,
        0x21 => Code::PageUp,
        0x22 => Code::PageDown,
        0x23 => Code::End,
        0x24 => Code::Home,
        0x25 => Code::ArrowLeft,
        0x26 => Code::ArrowUp,
        0x27 => Code::ArrowRight,
        0x28 => Code::ArrowDown,
        _ => return rules::extra_vk(vk),
    };
    Some(code)
}

fn vk_digit(vk: u16) -> Code {
    [
        Code::Digit0,
        Code::Digit1,
        Code::Digit2,
        Code::Digit3,
        Code::Digit4,
        Code::Digit5,
        Code::Digit6,
        Code::Digit7,
        Code::Digit8,
        Code::Digit9,
    ][(vk - 0x30) as usize]
}

fn vk_letter(vk: u16) -> Code {
    [
        Code::KeyA,
        Code::KeyB,
        Code::KeyC,
        Code::KeyD,
        Code::KeyE,
        Code::KeyF,
        Code::KeyG,
        Code::KeyH,
        Code::KeyI,
        Code::KeyJ,
        Code::KeyK,
        Code::KeyL,
        Code::KeyM,
        Code::KeyN,
        Code::KeyO,
        Code::KeyP,
        Code::KeyQ,
        Code::KeyR,
        Code::KeyS,
        Code::KeyT,
        Code::KeyU,
        Code::KeyV,
        Code::KeyW,
        Code::KeyX,
        Code::KeyY,
        Code::KeyZ,
    ][(vk - 0x41) as usize]
}

fn vk_function(vk: u16) -> Code {
    [
        Code::F1,
        Code::F2,
        Code::F3,
        Code::F4,
        Code::F5,
        Code::F6,
        Code::F7,
        Code::F8,
        Code::F9,
        Code::F10,
        Code::F11,
        Code::F12,
        Code::F13,
        Code::F14,
        Code::F15,
        Code::F16,
        Code::F17,
        Code::F18,
        Code::F19,
        Code::F20,
        Code::F21,
        Code::F22,
        Code::F23,
        Code::F24,
    ][(vk - 0x70) as usize]
}

fn vk_numpad(vk: u16) -> Code {
    [
        Code::Numpad0,
        Code::Numpad1,
        Code::Numpad2,
        Code::Numpad3,
        Code::Numpad4,
        Code::Numpad5,
        Code::Numpad6,
        Code::Numpad7,
        Code::Numpad8,
        Code::Numpad9,
    ][(vk - 0x60) as usize]
}

pub fn to_vk(code: Code) -> Option<u16> {
    (0u16..=u8::MAX as u16).find(|vk| from_vk(*vk) == Some(code))
}

pub fn is_modifier_vk(vk: u16) -> bool {
    [
        0x10, 0x11, 0x12, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C,
    ]
    .contains(&vk)
}

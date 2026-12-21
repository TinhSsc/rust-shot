use super::problem::{Problem, Reserved};
use super::{key_def, Binding, Mods, ALT, CTRL, SHIFT, WIN};
use global_hotkey::hotkey::Code;
use std::sync::OnceLock;

pub fn fixed_keys() -> &'static [(Mods, Code, &'static str)] {
    static FIXED: OnceLock<Vec<(Mods, Code, &'static str)>> = OnceLock::new();
    FIXED.get_or_init(|| {
        vec![
            (Mods::default(), Code::Escape, "Esc"),
            (Mods::default(), Code::F2, "F2"),
            (Mods::default(), Code::F3, "F3"),
            (Mods::default(), Code::Digit1, "1"),
            (Mods::default(), Code::Digit2, "2"),
            (Mods::default(), Code::Enter, "Enter"),
            (Mods::default(), Code::ArrowLeft, "←"),
            (Mods::default(), Code::ArrowRight, "→"),
            (Mods::default(), Code::ArrowUp, "↑"),
            (Mods::default(), Code::ArrowDown, "↓"),
        ]
    })
}

pub fn fixed_label(b: Binding) -> Option<&'static str> {
    fixed_keys()
        .iter()
        .find(|(_, k, _)| *k == b.key)
        .map(|(_, _, label)| *label)
}

fn is_function_key(code: Code) -> bool {
    matches!(
        code,
        Code::F1
            | Code::F2
            | Code::F3
            | Code::F4
            | Code::F5
            | Code::F6
            | Code::F7
            | Code::F8
            | Code::F9
            | Code::F10
            | Code::F11
            | Code::F12
            | Code::F13
            | Code::F14
            | Code::F15
            | Code::F16
            | Code::F17
            | Code::F18
            | Code::F19
            | Code::F20
            | Code::F21
            | Code::F22
            | Code::F23
            | Code::F24
    )
}

pub fn reserved(b: Binding) -> Option<Reserved> {
    reserved_combo(b)
}

fn reserved_combo(b: Binding) -> Option<Reserved> {
    let bits = b.mods.bits();
    if bits == (CTRL | ALT) && b.key == Code::Delete {
        return Some(Reserved::TaskManager);
    }
    if bits == WIN {
        let label = match b.key {
            Code::KeyL => return Some(Reserved::LockScreen),
            Code::KeyD => "Win + D",
            Code::KeyE => "Win + E",
            Code::KeyR => "Win + R",
            Code::KeyS => "Win + S",
            Code::KeyQ => "Win + Q",
            Code::KeyI => "Win + I",
            Code::KeyX => "Win + X",
            Code::Tab => "Win + Tab",
            Code::Space => "Win + Space",
            Code::ArrowLeft => "Win + ←",
            Code::ArrowRight => "Win + →",
            Code::ArrowUp => "Win + ↑",
            Code::ArrowDown => "Win + ↓",
            Code::Comma => "Win + ,",
            Code::Period => "Win + .",
            _ => "",
        };
        if !label.is_empty() {
            return Some(Reserved::System(label));
        }
    }
    if bits == (WIN | SHIFT) && b.key == Code::KeyS {
        return Some(Reserved::System("Win + Shift + S"));
    }
    if bits == (CTRL | SHIFT) && b.key == Code::Escape {
        return Some(Reserved::System("Ctrl + Shift + Esc"));
    }
    if bits == CTRL && b.key == Code::Escape {
        return Some(Reserved::System("Ctrl + Esc"));
    }
    if bits == ALT {
        let label = match b.key {
            Code::Tab => "Alt + Tab",
            Code::Escape => "Alt + Esc",
            Code::F4 => "Alt + F4",
            Code::Space => "Alt + Space",
            _ => "",
        };
        if !label.is_empty() {
            return Some(Reserved::System(label));
        }
    }
    None
}

pub fn validate(b: Binding) -> Result<(), Problem> {
    if let Some(reserved) = reserved_combo(b) {
        return Err(Problem::Reserved(reserved));
    }
    if key_def(b.key).is_none() {
        return Err(Problem::Unsupported);
    }
    if !b.has_mod()
        && !is_function_key(b.key)
        && b.key != Code::PrintScreen
        && b.key != Code::Escape
    {
        return Err(Problem::MissingModifier);
    }
    if let Some(label) = fixed_label(b) {
        return Err(Problem::Fixed(label));
    }
    Ok(())
}

pub fn warning(b: Binding) -> Option<Problem> {
    const COMMON: [&str; 15] = [
        "ctrl+c",
        "ctrl+v",
        "ctrl+x",
        "ctrl+z",
        "ctrl+y",
        "ctrl+a",
        "ctrl+s",
        "ctrl+f",
        "ctrl+p",
        "ctrl+w",
        "ctrl+t",
        "ctrl+n",
        "ctrl+shift+v",
        "ctrl+shift+t",
        "ctrl+shift+n",
    ];
    if b.mods.contains(CTRL) && b.mods.contains(ALT) {
        return Some(Problem::AltGr);
    }
    let bare = !b.has_mod() && (is_function_key(b.key) || b.key == Code::PrintScreen);
    if COMMON.contains(&b.canonical().as_str()) || bare {
        Some(Problem::Interference)
    } else {
        None
    }
}

pub const EXTRA_KEYS: &[(Code, &str, &str)] = &[
    (Code::Backquote, "backquote", "`"),
    (Code::Minus, "minus", "-"),
    (Code::Equal, "equal", "="),
    (Code::BracketLeft, "bracketleft", "["),
    (Code::BracketRight, "bracketright", "]"),
    (Code::Backslash, "backslash", "\\"),
    (Code::Semicolon, "semicolon", ";"),
    (Code::Quote, "quote", "'"),
    (Code::Comma, "comma", ","),
    (Code::Period, "period", "."),
    (Code::Slash, "slash", "/"),
    (Code::Pause, "pause", "Pause"),
    (Code::ScrollLock, "scrolllock", "Scroll Lock"),
    (Code::CapsLock, "capslock", "Caps Lock"),
    (Code::ContextMenu, "contextmenu", "Menu"),
    (Code::IntlBackslash, "intlbackslash", "Intl \\"),
    (Code::PrintScreen, "printscreen", "Print Screen"),
    (Code::Insert, "insert", "Insert"),
    (Code::Home, "home", "Home"),
    (Code::End, "end", "End"),
    (Code::PageUp, "pageup", "Page Up"),
    (Code::PageDown, "pagedown", "Page Down"),
    (Code::ArrowLeft, "left", "←"),
    (Code::ArrowUp, "up", "↑"),
    (Code::ArrowRight, "right", "→"),
    (Code::ArrowDown, "down", "↓"),
    (Code::NumpadAdd, "numpadadd", "Num +"),
    (Code::NumpadSubtract, "numpadsubtract", "Num −"),
    (Code::NumpadMultiply, "numpadmultiply", "Num *"),
    (Code::NumpadDivide, "numpaddivide", "Num /"),
    (Code::NumpadDecimal, "numpaddecimal", "Num ."),
    (Code::Space, "space", "Space"),
    (Code::Tab, "tab", "Tab"),
    (Code::Enter, "enter", "Enter"),
    (Code::Backspace, "backspace", "Backspace"),
    (Code::Delete, "delete", "Delete"),
    (Code::Escape, "escape", "Esc"),
];

pub fn extra_vk(vk: u16) -> Option<Code> {
    Some(match vk {
        0x13 => Code::Pause,
        0x14 => Code::CapsLock,
        0x5D => Code::ContextMenu,
        0x91 => Code::ScrollLock,
        0x2C => Code::PrintScreen,
        0x2D => Code::Insert,
        0x2E => Code::Delete,
        0xBA => Code::Semicolon,
        0xBB => Code::Equal,
        0xBC => Code::Comma,
        0xBD => Code::Minus,
        0xBE => Code::Period,
        0xBF => Code::Slash,
        0xC0 => Code::Backquote,
        0xDB => Code::BracketLeft,
        0xDC => Code::Backslash,
        0xDD => Code::BracketRight,
        0xDE => Code::Quote,
        0xE2 => Code::IntlBackslash,
        0x6A => Code::NumpadMultiply,
        0x6B => Code::NumpadAdd,
        0x92 => Code::NumpadEqual,
        0x6D => Code::NumpadSubtract,
        0x6E => Code::NumpadDecimal,
        0x6F => Code::NumpadDivide,
        _ => return None,
    })
}

use super::*;
use global_hotkey::hotkey::{Code, HotKey};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Binding {
    pub mods: Mods,
    pub key: Code,
}

impl Binding {
    pub fn new(mods: Mods, key: Code) -> Self {
        Self { mods, key }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut mods = Mods::default();
        let mut key = None;
        for raw in text.split('+').map(str::trim).filter(|s| !s.is_empty()) {
            let token = raw.to_ascii_lowercase().replace(' ', "");
            match token.as_str() {
                "ctrl" | "control" | "ctl" => mods.insert(CTRL),
                "alt" | "option" => mods.insert(ALT),
                "shift" => mods.insert(SHIFT),
                "win" | "super" | "meta" | "windows" => mods.insert(WIN),
                other => {
                    if key.is_some() {
                        return None;
                    }
                    let alias = match other {
                        "esc" => "escape",
                        "del" => "delete",
                        "ins" => "insert",
                        "pgup" => "pageup",
                        "pgdn" | "pgdown" => "pagedown",
                        "prtsc" | "prtscr" | "print" => "printscreen",
                        "spacebar" => "space",
                        "return" => "enter",
                        "uparrow" => "up",
                        "downarrow" => "down",
                        "leftarrow" => "left",
                        "rightarrow" => "right",
                        "numpadenter" => "enter",
                        "numadd" => "numpadadd",
                        "numsub" => "numpadsubtract",
                        "nummul" => "numpadmultiply",
                        "numdiv" => "numpaddivide",
                        _ => other,
                    };
                    key = Some(key_by_token(alias)?.code);
                }
            }
        }
        Some(Self { mods, key: key? })
    }

    pub fn canonical(self) -> String {
        let mut parts: Vec<String> = self.mods.tokens().into_iter().map(str::to_owned).collect();
        parts.push(key_def(self.key).map_or_else(
            || self.key.to_string().to_ascii_lowercase(),
            |k| k.token.to_owned(),
        ));
        parts.join("+")
    }

    pub fn text(self) -> String {
        let mut parts: Vec<String> = self.mods.labels().into_iter().map(str::to_owned).collect();
        parts.push(key_label(self.key));
        parts.join(" + ")
    }

    pub fn chips(self) -> Vec<String> {
        let mut parts: Vec<String> = self.mods.labels().into_iter().map(str::to_owned).collect();
        parts.push(key_label(self.key));
        parts
    }

    pub fn hotkey(self) -> HotKey {
        HotKey::new(Some(self.mods.modifiers()), self.key)
    }

    pub fn has_mod(self) -> bool {
        !self.mods.empty()
    }
}

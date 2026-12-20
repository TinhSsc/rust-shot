use global_hotkey::hotkey::Modifiers;

pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const SHIFT: u8 = 4;
pub const WIN: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Mods(u8);

impl Mods {
    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn empty(self) -> bool {
        self.0 == 0
    }

    pub fn contains(self, bit: u8) -> bool {
        self.0 & bit != 0
    }

    pub fn insert(&mut self, bit: u8) {
        self.0 |= bit & (CTRL | ALT | SHIFT | WIN);
    }

    pub fn remove(&mut self, bit: u8) {
        self.0 &= !(bit & (CTRL | ALT | SHIFT | WIN));
    }

    pub fn labels(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for (bit, name) in [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, "Shift"), (WIN, "Win")] {
            if self.contains(bit) {
                out.push(name);
            }
        }
        out
    }

    pub fn tokens(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for (bit, name) in [(CTRL, "ctrl"), (ALT, "alt"), (SHIFT, "shift"), (WIN, "win")] {
            if self.contains(bit) {
                out.push(name);
            }
        }
        out
    }

    pub fn modifiers(self) -> Modifiers {
        let mut m = Modifiers::empty();
        if self.contains(CTRL) {
            m |= Modifiers::CONTROL;
        }
        if self.contains(ALT) {
            m |= Modifiers::ALT;
        }
        if self.contains(SHIFT) {
            m |= Modifiers::SHIFT;
        }
        if self.contains(WIN) {
            m |= Modifiers::SUPER;
        }
        m
    }
}

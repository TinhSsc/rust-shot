#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reserved {
    TaskManager,
    LockScreen,
    System(&'static str),
}

impl Reserved {
    pub fn overridable(self) -> bool {
        matches!(self, Self::System(_))
    }
    pub fn detail(self) -> &'static str {
        match self {
            Self::TaskManager => "Ctrl + Alt + Delete",
            Self::LockScreen => "Win + L",
            Self::System(label) => label,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    MissingModifier,
    Reserved(Reserved),
    Fixed(&'static str),
    Interference,
    AltGr,
    Unsupported,
}

impl Problem {
    pub fn text(self, vi: bool) -> String {
        crate::i18n::labels::problem(self, crate::i18n::Language::from_vi(vi))
    }
}

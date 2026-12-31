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
        let (key, arg) = match self {
            Self::Reserved(r) => ("Reserved", r.detail().to_owned()),
            Self::Fixed(label) => ("Fixed", label.to_owned()),
            _ => (
                match self {
                    Self::MissingModifier => "MissingModifier",
                    Self::Interference => "Interference",
                    Self::AltGr => "AltGr",
                    Self::Unsupported => "Unsupported",
                    _ => "",
                },
                String::new(),
            ),
        };
        let key = if key.is_empty() {
            format!("{self:?}")
        } else {
            key.into()
        };
        crate::i18n::labels::shortcuts::problem(&key, &arg, crate::i18n::Language::from_vi(vi))
    }
}

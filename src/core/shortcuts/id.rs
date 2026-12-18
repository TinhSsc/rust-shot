use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Id {
    #[default]
    Shot,
    Record,
    Pause,
    Stop,
    Show,
}

impl Id {
    pub const ALL: [Id; 5] = [Id::Shot, Id::Record, Id::Pause, Id::Stop, Id::Show];

    pub fn key(self) -> &'static str {
        match self {
            Self::Shot => "shot",
            Self::Record => "record",
            Self::Pause => "pause",
            Self::Stop => "stop",
            Self::Show => "show",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|id| *id == self).unwrap_or(0)
    }

    pub fn legacy_index(self) -> Option<usize> {
        match self {
            Self::Shot => Some(0),
            Self::Record => Some(1),
            Self::Pause => Some(2),
            Self::Show => Some(3),
            Self::Stop => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    Global,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    Default,
    Custom,
}

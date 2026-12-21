//! State types for the Settings -> Shortcuts page (UI lives in `features::shortcuts::ui`).

use crate::core::shortcuts::{self as sc, Binding, Id, Problem};
use eframe::egui::Rect;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ScFilter {
    #[default]
    All,
    Bound,
    Unbound,
    Disabled,
    Conflict,
    Error,
    Changed,
}

pub struct Capture {
    pub id: Id,
    pub keys: crate::platform::keys::Keys,
    pub mods: sc::Mods,
}

#[derive(Clone)]
pub enum Popover {
    Conflict {
        id: Id,
        staged: Binding,
        other: Id,
        enable: bool,
    },
    RestoreConflict {
        id: Id,
        staged: Binding,
        other: Id,
    },
    External {
        id: Id,
        staged: Binding,
        retry: bool,
        all: bool,
        taken: bool,
    },
    Warn {
        id: Id,
        staged: Binding,
        problem: Problem,
    },
    Problem {
        id: Id,
        staged: Option<Binding>,
        problem: Problem,
    },
    WindowsConflict {
        id: Id,
        staged: Binding,
        reserved: &'static str,
    },
}

#[derive(Clone, Copy)]
pub enum ToastKind {
    Assigned { id: Id, key: Binding },
    Cleared { id: Id },
    Disabled { id: Id },
    Overwritten { from: Id, to: Id, key: Binding },
    Restored { id: Id },
    RestoredAll,
    Undone,
}

pub struct Toast {
    pub kind: ToastKind,
    pub before: Option<sc::Shortcuts>,
    pub until: Instant,
}

pub struct Undo {
    pub before: sc::Shortcuts,
    pub until: Instant,
}

pub struct ShortcutUi {
    pub search: String,
    pub filter: ScFilter,
    pub capture: Option<Capture>,
    pub popover: Option<Popover>,
    pub undo: Option<Undo>,
    pub toast: Option<Toast>,
    pub highlight: Option<(Id, Instant)>,
    pub reveal: Option<Id>,
    pub row_rects: Vec<(Id, Rect)>,
    pub confirm_all: bool,
    pub bounds: Rect,
    pub retry_id: Option<Id>,
    pub pending_all: bool,
    pub saved_filter: Option<(String, ScFilter)>,
    pub onboarding: bool,
    pub onboarding_done: bool,
}

impl Default for ShortcutUi {
    fn default() -> Self {
        Self {
            search: String::new(),
            filter: ScFilter::All,
            capture: None,
            popover: None,
            undo: None,
            toast: None,
            highlight: None,
            reveal: None,
            row_rects: Vec::new(),
            confirm_all: false,
            bounds: Rect::NOTHING,
            retry_id: None,
            pending_all: false,
            saved_filter: None,
            onboarding: false,
            onboarding_done: false,
        }
    }
}

impl Popover {
    pub fn row(&self) -> Id {
        match self {
            Self::Conflict { id, .. }
            | Self::RestoreConflict { id, .. }
            | Self::External { id, .. }
            | Self::Warn { id, .. }
            | Self::Problem { id, .. }
            | Self::WindowsConflict { id, .. } => *id,
        }
    }
}

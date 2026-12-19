//! Settings -> Shortcuts page: state, search, actions, popovers and painting.

pub(crate) use crate::core::shortcuts::{self as sc, Binding, Id, Problem};
pub(crate) use crate::core::{icons::Icon, theme};
pub(crate) use crate::features::shortcuts::{conflict, ops};
pub(crate) use crate::i18n::Language;
pub(crate) use crate::platform::hotkeys::Failure;
pub(crate) use crate::settings::preferences::Preferences;
pub(crate) use eframe::egui::*;
pub(crate) use std::time::{Duration, Instant};

mod actions;
mod capture;
mod overlays;
mod page;
mod paint;
mod popover;
mod popover_body;
mod problem_popover;
mod row;
mod row_paint;
mod search;
mod state;
mod toast;

pub(crate) use actions::*;
pub(crate) use capture::*;
pub(crate) use overlays::*;
pub use page::page;
pub(crate) use paint::*;
pub(crate) use popover::*;
pub(crate) use popover_body::*;
pub(crate) use problem_popover::*;
pub(crate) use row::*;
pub(crate) use row_paint::*;
pub(crate) use search::*;
pub use state::{Capture, Popover, ScFilter, ShortcutUi, Toast, ToastKind, Undo};
pub(crate) use toast::*;

pub struct Ctx<'a> {
    pub prefs: &'a mut Preferences,
    pub sc: &'a mut ShortcutUi,
    pub sc_errors: &'a [Option<Failure>; crate::core::shortcuts::COUNT],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Action {
    None,
}

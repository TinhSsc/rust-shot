use crate::platform::{hotkeys::Failure, overlay, tooltips};
use eframe::egui::{Rect, Ui};
mod controls;
mod history;
mod kinds;
mod motion;
mod options;
mod paint;
pub(crate) mod panels;
pub(crate) mod shortcuts;
mod state;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(debug_assertions)]
#[cfg(debug_assertions)]
pub(crate) mod trace;
#[cfg(test)]
pub(crate) use crate::core::clock::Snapshot;
pub(crate) use crate::core::{icons::Icon, theme};
pub(crate) use crate::i18n::Language;
pub(crate) use crate::settings::preferences::Preferences;
pub(crate) use crate::{Mode, Region};
pub(crate) use eframe::egui::*;
pub(crate) use kinds::*;
#[cfg(test)]
pub(crate) use paint::Tween;
pub(crate) use paint::{hit, icon_button, icon_menu_button, label, rect};
pub(crate) use paint::{render, reset_animation, setup};
pub(crate) use state::*;
pub(crate) use std::{sync::Arc, time::Instant};

pub(super) fn tooltip_describe(ui: &mut Ui, r: Rect, label: &str) {
    tooltips::describe(ui, r, label);
}
pub(super) fn overlay_windows_detailed() -> Vec<(u64, String, Region)> {
    overlay::windows_detailed()
}

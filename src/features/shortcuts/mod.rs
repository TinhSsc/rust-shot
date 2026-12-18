//! Shortcut feature: conflict detection, pure operations and shortcut UI.

pub mod adapter;
pub mod conflict;
pub mod ops;
#[cfg(test)]
mod shortcut_tests;
#[cfg(test)]
mod shortcut_ui_tests;
#[cfg(test)]
mod tests;
pub mod ui;

#[allow(unused_imports)]
pub use crate::core::shortcuts::*;

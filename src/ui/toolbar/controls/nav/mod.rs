use super::super::*;

pub(super) struct Nav<'a> {
    pub(super) ui: &'a mut Ui,
    pub(super) r: Rect,
    pub(super) p: &'a theme::Palette,
    pub(super) reduce: bool,
    pub(super) static_buttons: bool,
    pub(super) static_icons: bool,
    pub(super) opacity: f32,
    pub(super) moving: bool,
}

mod base;
mod idle;
mod recording;
pub(crate) use base::record_tip;

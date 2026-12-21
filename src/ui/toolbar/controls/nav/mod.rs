use super::super::*;

pub(super) const FOLD_SLOT: f32 = 39.;
pub(super) const FADE_ZONE: f32 = 16.;

#[derive(Clone, Copy)]
pub(super) struct NavLayout {
    pub(super) width: f32,
    pub(super) w: f32,
    pub(super) narrow: bool,
    pub(super) recording: bool,
    pub(super) expand: f32,
    pub(super) extra: f32,
    pub(super) shift: f32,
}

impl NavLayout {
    pub(super) fn new(width: f32, narrow: bool, recording: bool) -> Self {
        let w = if narrow {
            width - (width - 124.).clamp(0., CLOSE_SLOT)
        } else {
            width
        };
        let expand = if narrow {
            0.
        } else {
            ((w - 124.) / (406. - 124.)).clamp(0., 1.)
        };
        let base = if narrow { 228. } else { 406. };
        let extra = (w - base).round().clamp(0., 132.);
        let shift = (w - base).clamp(-8., 132.);
        Self {
            width,
            w,
            narrow,
            recording,
            expand,
            extra,
            shift,
        }
    }
    pub(super) fn content_right(&self) -> f32 {
        (self.width - FOLD_SLOT).max(0.)
    }
    pub(super) fn alpha(&self, right: f32) -> f32 {
        ((self.content_right() - right) / FADE_ZONE).clamp(0., 1.)
    }
}

pub(super) struct Nav<'a> {
    pub(super) ui: &'a mut Ui,
    pub(super) r: Rect,
    pub(super) p: &'a theme::Palette,
    pub(super) reduce: bool,
    pub(super) motion_reduced: bool,
    pub(super) static_buttons: bool,
    pub(super) static_icons: bool,
    pub(super) moving: bool,
    pub(super) layout: NavLayout,
}

mod base;
mod idle;
mod recording;
pub(crate) use base::record_tip;

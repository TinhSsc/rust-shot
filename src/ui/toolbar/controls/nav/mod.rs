use super::super::*;

pub(super) const FOLD_SLOT: f32 = 39.;
pub(super) const FADE_ZONE: f32 = 16.;

#[derive(Clone, Copy)]
pub(in crate::ui::toolbar) struct NavLayout {
    pub(super) width: f32,
    pub(super) w: f32,
    pub(super) expand: f32,
    pub(super) extra: f32,
    pub(super) shift: f32,
}

impl NavLayout {
    /// `width` is the NAV content width: the close slot has already been removed
    /// by `controls::row`, so narrow mode must not subtract it a second time.
    pub(in crate::ui::toolbar) fn new(width: f32, narrow: bool) -> Self {
        let width = width.max(0.);
        let w = width;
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
    pub(in crate::ui::toolbar) fn idle_base_x(&self, narrow: bool) -> f32 {
        if narrow {
            88.
        } else {
            192.
        }
    }
    pub(in crate::ui::toolbar) fn line_x(&self) -> f32 {
        288. + self.shift
    }
    pub(in crate::ui::toolbar) fn mic_x(&self) -> f32 {
        self.line_x() - 10.
    }
    pub(in crate::ui::toolbar) fn utilities_x(&self) -> f32 {
        312. + self.shift
    }
    pub(in crate::ui::toolbar) fn recording_utilities_x(&self) -> f32 {
        303. + (self.width - 398.).max(0.)
    }
    pub(in crate::ui::toolbar) fn recording_mic_x(&self) -> f32 {
        267.
    }
    pub(in crate::ui::toolbar) fn recording_snap_x(&self) -> f32 {
        195.
    }
    pub(in crate::ui::toolbar) fn recording_scope_x(&self) -> f32 {
        231.
    }
    pub(in crate::ui::toolbar) fn live_mic_x(&self) -> f32 {
        112.
    }
    pub(in crate::ui::toolbar) fn live_system_x(&self) -> f32 {
        145.
    }
    pub(in crate::ui::toolbar) fn live_pause_x(&self) -> f32 {
        203.
    }
    pub(in crate::ui::toolbar) fn live_stop_x(&self) -> f32 {
        272.
    }
    pub(in crate::ui::toolbar) fn live_snap_x(&self) -> f32 {
        314.
    }
    pub(in crate::ui::toolbar) fn live_scope_x(&self) -> f32 {
        345.
    }
    pub(in crate::ui::toolbar) fn narrow_pause_x(&self) -> f32 {
        111.
    }
    pub(in crate::ui::toolbar) fn narrow_stop_x(&self) -> f32 {
        147.
    }
    pub(in crate::ui::toolbar) fn selection_mic_x(&self) -> f32 {
        241.
    }
    pub(in crate::ui::toolbar) fn more_x(&self) -> f32 {
        // One full gap from the Fold slot; still inside the narrow Video layout.
        self.fold_x() - 33.
    }
    pub(super) fn fold_x(&self) -> f32 {
        self.width - 23.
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
    pub(super) row: u8,
    pub(super) layout: NavLayout,
}

mod audio;
mod base;
mod idle;
mod model;
mod record_button;
mod recording;
mod strip;
pub(in crate::ui::toolbar) use base::gear_angle;
pub(crate) use base::record_tip;
pub(in crate::ui::toolbar) use model::{
    fold_tip, mic_icon, mic_tip, reset_tip, resolve_state, scope_icon, scope_label, scope_tip,
    system_icon, system_tip, NavState, NavTone, NavVisual,
};

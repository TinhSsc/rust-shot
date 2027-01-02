use crate::{
    core::theme::native::{PILL, PILL_TEXT},
    Region,
};
use layer::{Events, Layer};
use render::ActiveLayout;
use std::sync::mpsc::Receiver;
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::HFONT,
    UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture},
};
mod effects;
#[cfg(test)]
mod effects_tests;
mod layer;
mod layout;
#[cfg(test)]
mod perf_tests;
mod render;
#[cfg(test)]
mod render_tests;
mod win32;
pub use win32::{
    exclude, invalidate_displays, is_full_monitor, monitor_at_or_first, monitors, screen,
    set_excluded, windows, windows_detailed,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drag {
    Start(i32, i32),
    Move(i32, i32),
    End(i32, i32),
    Cancel,
}

/// Fixed line style of a capture border. Dashes are static: the pattern never
/// moves, so a static border costs no repaints at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BorderDraw {
    #[default]
    Solid,
    Dashed,
}

#[derive(Clone, Default, PartialEq)]
pub struct Effects {
    pub dragging: bool,
    pub opacity: u8,
    /// Whether corner handles may be drawn on the selection (window and
    /// full-screen scopes render a bare border instead).
    pub handles: bool,
    pub recording: Option<(Region, u32, String, BorderDraw)>,
    pub flash: Option<(Region, u8, u8)>,
    pub fade: Option<(Option<Region>, u8)>,
}

pub(super) struct PublishedActive {
    selection: Option<Region>,
    dragging: bool,
    handles: bool,
    opacity: u8,
    hint_on: bool,
    hint_text: String,
    layout: ActiveLayout,
}

pub(super) struct PublishedPassive {
    fx: Effects,
    bounds: Region,
}

#[derive(Clone)]
pub(super) struct PillCache {
    pub w: i32,
    pub h: i32,
    pub font_px: i32,
    pub text: (i32, i32),
}

#[derive(Clone)]
pub(super) struct HintCache {
    pub text: String,
    pub font_px: i32,
    pub size: (i32, i32),
}

#[derive(Clone)]
pub(super) struct LabelCache {
    pub text: String,
    pub size: (i32, i32),
}

include!("mod.rsinc");

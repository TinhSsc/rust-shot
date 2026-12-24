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

#[derive(Clone, Default, PartialEq)]
pub struct Effects {
    pub dragging: bool,
    pub phase: usize,
    pub opacity: u8,
    pub recording: Option<(Region, u32, String, Option<usize>)>,
    pub flash: Option<(Region, u8, u8)>,
    pub fade: Option<(Option<Region>, u8)>,
}

pub(super) struct PublishedActive {
    selection: Option<Region>,
    others: Vec<Region>,
    dragging: bool,
    phase: usize,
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

pub struct Overlay {
    passive: Layer,
    fx: Effects,
    passive_on: bool,
    input: Layer,
    canvas: super::bitmap::Bitmap,
    passive_canvas: Option<super::bitmap::Bitmap>,
    fade_canvas: Option<super::bitmap::Bitmap>,
    fade_base: Option<(Option<Region>, Region)>,
    scale: f32,
    _events: Box<Events>,
    pub rx: Receiver<Drag>,
    pub screen: Region,
    toolbar: HWND,
    last: Option<Region>,
    layout: Option<(Region, Option<Region>, bool, Region, bool)>,
    region: Option<(Region, Option<Region>, i32)>,
    placement: Option<(i32, i32, i32, i32, bool)>,
    pub topmost: bool,
    pub excluded: bool,
    wanted_hint_on: bool,
    wanted_hint_text: String,
    wanted_selection: Option<Region>,
    wanted_others: Vec<Region>,
    visible: bool,
    published_active: Option<PublishedActive>,
    published_passive: Option<PublishedPassive>,
    active_valid: bool,
    passive_valid: bool,
    text_buf: Vec<u16>,
    hint_buf: Vec<u16>,
    label_buf: Vec<u16>,
    pill_cache: Option<PillCache>,
    hint_cache: Option<HintCache>,
    label_cache: Option<LabelCache>,
    font: HFONT,
    font_px: i32,
}

impl Overlay {
    pub fn set_capture_excluded(&mut self, excluded: bool) -> bool {
        let results = [
            win32::set_excluded(self.passive.0, excluded),
            win32::set_excluded(self.toolbar, excluded),
            win32::set_excluded(self.input.0, excluded),
        ];
        self.excluded = resolved_excluded(excluded, results);
        self.excluded
    }
    pub fn hide(&mut self) {
        #[cfg(debug_assertions)]
        crate::core::trace::hidden();
        self.passive.hide();
        self.passive_on = false;
        self.fx = Effects {
            opacity: 255,
            ..Default::default()
        };
        unsafe {
            if GetCapture() == self.input.0 {
                ReleaseCapture();
            }
        }
        self.input.hide();
        while self.rx.try_recv().is_ok() {}

        self.layout = None;
        self.last = None;
        self.wanted_selection = None;
        self.wanted_others.clear();
        self.wanted_hint_on = false;
        self.wanted_hint_text.clear();
        self.visible = false;
        self.published_active = None;
        self.published_passive = None;
        self.active_valid = false;
        self.passive_valid = false;
        self.fade_base = None;
    }
}

/// Overlay is excluded from capture only when requested and all HWNDs applied.
pub(crate) fn resolved_excluded(requested: bool, results: [bool; 3]) -> bool {
    requested && results.into_iter().all(|ok| ok)
}

use crate::{
    core::theme::native::{self, PILL, PILL_TEXT},
    Region,
};
use layer::{Events, Layer};
use std::sync::mpsc::Receiver;
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::HFONT,
    UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture},
};
mod effects;
mod layer;
mod layout;
mod win32;
pub use win32::{exclude, monitors, screen, windows};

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

pub struct Overlay {
    passive: Layer,
    fx: Effects,
    passive_on: bool,
    input: Layer,
    canvas: super::bitmap::Bitmap,
    scale: f32,
    _events: Box<Events>,
    pub rx: Receiver<Drag>,
    pub screen: Region,
    toolbar: HWND,
    last: Option<Region>,
    layout: Option<(Region, Option<Region>, bool, Region)>,
    pub excluded: bool,
    hint_on: bool,
    hint_text: String,
    font: HFONT,
    font_px: i32,
}

impl Overlay {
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
    }
}

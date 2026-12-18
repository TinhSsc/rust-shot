use super::layer::mouse;
use super::{exclude, screen, Effects, Events, Layer, Overlay};
use crate::Region;
use eframe::egui;
use std::{ptr::null_mut, sync::mpsc};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Shell::SetWindowSubclass, WindowsAndMessaging::*},
    },
};
impl Overlay {
    pub fn new(toolbar: HWND, ctx: egui::Context) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let events = Box::new(Events { tx, ctx });
        let bounds = screen();
        let canvas = super::super::bitmap::Bitmap::new(bounds.w, bounds.h)?;
        let input = Layer::new()?;
        let input_hwnd = input.0;
        let passive = Layer::new()?;
        unsafe {
            let style = GetWindowLongW(passive.0, GWL_EXSTYLE);
            SetWindowLongW(passive.0, GWL_EXSTYLE, style | WS_EX_TRANSPARENT as i32);
        }
        let safe = exclude(passive.0);
        unsafe {
            if SetWindowSubclass(
                input.0,
                Some(mouse),
                1,
                (&*events as *const Events) as usize,
            ) == 0
            {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(Self {
            input,
            passive,
            fx: Effects {
                opacity: 255,
                ..Default::default()
            },
            passive_on: false,
            canvas,
            scale: 1.,
            _events: events,
            rx,
            toolbar,
            screen: bounds,
            last: None,
            layout: None,
            excluded: exclude(toolbar) && exclude(input_hwnd) && safe,
            hint_on: false,
            hint_text: String::new(),
            font: null_mut(),
            font_px: 0,
        })
    }

    pub(super) fn pill_font(&mut self) -> HFONT {
        let px = (13. * self.scale).round().max(8.) as i32;
        if self.font.is_null() || self.font_px != px {
            unsafe {
                if !self.font.is_null() {
                    DeleteObject(self.font);
                }
                self.font = CreateFontW(
                    -px,
                    0,
                    0,
                    0,
                    FW_NORMAL as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_TT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32,
                    CLEARTYPE_QUALITY as u32,
                    DEFAULT_PITCH as u32,
                    w!("Segoe UI"),
                );
                self.font_px = px;
            }
        }
        self.font
    }
    pub fn layout(&mut self, nav: Region, panel: Option<Region>, select: bool, scale: f32) {
        let bounds = screen();
        if self.screen != bounds {
            if let Ok(canvas) = super::super::bitmap::Bitmap::new(bounds.w, bounds.h) {
                self.screen = bounds;
                self.canvas = canvas;
                self.last = None;
            } else {
                return;
            }
        }
        let layout = (nav, panel, select, bounds);
        if self.layout == Some(layout) && scale == self.scale {
            return;
        }
        let redraw = self.layout.is_none_or(|l| !l.2 || l.3 != bounds) || scale != self.scale;
        self.layout = Some(layout);
        self.scale = scale;
        let area = panel.map_or(nav, |r| Region {
            x: r.x.min(nav.x),
            y: r.y.min(nav.y),
            w: (r.x + r.w).max(nav.x + nav.w) - r.x.min(nav.x),
            h: (r.y + r.h).max(nav.y + nav.h) - r.y.min(nav.y),
        });
        unsafe {
            let rounded = |r: Region, d: i32| {
                CreateRoundRectRgn(
                    r.x - 2 - area.x,
                    r.y - 2 - area.y,
                    r.x - 2 - area.x + r.w + 5,
                    r.y - 2 - area.y + r.h + 5,
                    d + 4,
                    d + 4,
                )
            };
            let shape = if nav.w == 0 {
                CreateRectRgn(0, 0, 0, 0)
            } else {
                rounded(nav, nav.h)
            };
            if let Some(r) = panel {
                let extra = rounded(r, (32. * scale) as i32);
                CombineRgn(shape, shape, extra, RGN_OR);
                DeleteObject(extra);
            }
            if SetWindowRgn(self.toolbar, shape, 0) == 0 {
                DeleteObject(shape);
            }
            SetWindowPos(
                self.toolbar,
                HWND_TOPMOST,
                area.x,
                area.y,
                area.w
                    .max((crate::core::layout::MAX_WIDTH * scale).round() as i32),
                area.h
                    + if panel.is_none() {
                        (2. * scale).ceil() as i32
                    } else {
                        0
                    },
                SWP_NOACTIVATE,
            );
        }
        if select {
            self.input.difference(
                bounds,
                Region {
                    x: area.x - bounds.x,
                    y: area.y - bounds.y,
                    ..area
                },
            );
            if redraw {
                self.paint(None);
            }
            self.input.show(self.toolbar, bounds);
        } else {
            self.input.hide();
        }
    }
}

use super::Overlay;
use crate::Region;
use eframe::egui;
use std::{ptr::null_mut, sync::mpsc};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Shell::SetWindowSubclass, WindowsAndMessaging::*},
};
impl Overlay {
    pub fn new(toolbar: HWND, ctx: egui::Context) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let events = Box::new(super::layer::Events { tx, ctx });
        let bounds = super::screen();
        let canvas = super::super::bitmap::Bitmap::new(bounds.w, bounds.h)?;
        let input = super::layer::Layer::new()?;
        let input_hwnd = input.0;
        let passive = super::layer::Layer::new()?;
        unsafe {
            let style = GetWindowLongW(passive.0, GWL_EXSTYLE);
            SetWindowLongW(passive.0, GWL_EXSTYLE, style | WS_EX_TRANSPARENT as i32);
        }
        let safe = super::exclude(passive.0);
        unsafe {
            if SetWindowSubclass(
                input.0,
                Some(super::layer::mouse),
                1,
                (&*events as *const super::layer::Events) as usize,
            ) == 0
            {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(Self {
            input,
            passive,
            fx: super::Effects {
                opacity: 255,
                ..Default::default()
            },
            passive_on: false,
            canvas,
            passive_canvas: None,
            fade_canvas: None,
            fade_base: None,
            scale: 1.,
            _events: events,
            rx,
            toolbar,
            screen: bounds,
            last: None,
            layout: None,
            region: None,
            placement: None,
            topmost: true,
            excluded: super::exclude(toolbar) && super::exclude(input_hwnd) && safe,
            wanted_hint_on: false,
            wanted_hint_text: String::new(),
            wanted_selection: None,
            wanted_others: Vec::new(),
            visible: false,
            published_active: None,
            published_passive: None,
            active_valid: false,
            passive_valid: false,
            text_buf: Vec::new(),
            hint_buf: Vec::new(),
            label_buf: Vec::new(),
            pill_cache: None,
            hint_cache: None,
            label_cache: None,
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
                    windows_sys::core::w!("Segoe UI"),
                );
                self.font_px = px;
            }
        }
        self.font
    }
    fn sync_surface(&mut self, bounds: Region) -> bool {
        if self.screen == bounds {
            return true;
        }
        if let Ok(canvas) = super::super::bitmap::Bitmap::new(bounds.w, bounds.h) {
            self.screen = bounds;
            self.canvas = canvas;
            self.passive_canvas = None;
            self.fade_canvas = None;
            self.fade_base = None;
            if self.passive_on {
                self.passive.hide();
                self.passive_on = false;
            }
            self.last = None;
            self.layout = None;
            self.published_active = None;
            self.published_passive = None;
            self.active_valid = false;
            self.passive_valid = false;
            true
        } else {
            false
        }
    }
    fn place_toolbar(
        &mut self,
        nav: Region,
        panel: Option<Region>,
        area: Region,
        scale: f32,
        moving: bool,
    ) {
        self.apply_region(nav, panel, area, scale);
        if !moving {
            self.place_window(area, panel.is_some(), scale);
        }
    }
    fn apply_region(&mut self, nav: Region, panel: Option<Region>, area: Region, scale: f32) {
        let local = |r: Region| Region {
            x: r.x - area.x,
            y: r.y - area.y,
            w: r.w,
            h: r.h,
        };
        let nav_local = local(nav);
        let panel_local = panel.map(local);
        let radius = (32. * scale) as i32;
        let key = (nav_local, panel_local, radius);
        if self.region == Some(key) {
            return;
        }
        unsafe {
            let rounded = |r: Region, d: i32| {
                CreateRoundRectRgn(
                    r.x - 2,
                    r.y - 2,
                    r.x - 2 + r.w + 5,
                    r.y - 2 + r.h + 5,
                    d + 4,
                    d + 4,
                )
            };
            let shape = if nav_local.w == 0 {
                CreateRectRgn(0, 0, 0, 0)
            } else {
                rounded(nav_local, nav_local.h)
            };
            if let Some(r) = panel_local {
                let extra = rounded(r, radius);
                CombineRgn(shape, shape, extra, RGN_OR);
                DeleteObject(extra);
            }
            if SetWindowRgn(self.toolbar, shape, 0) == 0 {
                DeleteObject(shape);
            } else {
                self.region = Some(key);
            }
        }
    }
    fn place_window(&mut self, area: Region, panel_open: bool, scale: f32) {
        let w = area
            .w
            .max((crate::core::layout::MAX_WIDTH * scale).round() as i32);
        let h = area.h
            + if panel_open {
                0
            } else {
                (2. * scale).ceil() as i32
            };
        let topmost = self.topmost;
        let key = (area.x, area.y, w, h, topmost);
        if self.placement == Some(key) {
            return;
        }
        let insert_after = if topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            if SetWindowPos(
                self.toolbar,
                insert_after,
                area.x,
                area.y,
                w,
                h,
                SWP_NOACTIVATE,
            ) != 0
            {
                self.placement = Some(key);
            }
        }
    }
    pub fn set_topmost(&mut self, topmost: bool) {
        if self.topmost != topmost {
            self.topmost = topmost;
            self.placement = None;
        }
    }
    fn show_input(&mut self, select: bool, bounds: Region, redraw: bool) {
        if select {
            if redraw || !self.visible {
                self.active_valid = false;
                self.published_active = None;
                self.last = None;
            }
            self.visible = true;
            self.input.show(self.toolbar, bounds);
        } else {
            if self.visible || self.published_active.is_some() {
                self.active_valid = false;
                self.published_active = None;
                self.last = None;
            }
            self.visible = false;
            self.input.hide();
        }
    }
    pub fn layout(
        &mut self,
        nav: Region,
        panel: Option<Region>,
        select: bool,
        scale: f32,
        moving: bool,
    ) {
        let bounds = super::screen();
        if !self.sync_surface(bounds) {
            return;
        }
        let layout = (nav, panel, select, bounds, moving);
        if self.layout == Some(layout) && scale == self.scale {
            return;
        }
        let scale_changed = scale != self.scale;
        let redraw = self.layout.is_none_or(|l| !l.2 || l.3 != bounds) || scale_changed;
        self.layout = Some(layout);
        self.scale = scale;
        if scale_changed {
            self.active_valid = false;
            self.published_active = None;
            self.last = None;
            self.passive_valid = false;
            self.passive_canvas = None;
            self.fade_canvas = None;
            self.fade_base = None;
            self.published_passive = None;
            self.pill_cache = None;
            self.hint_cache = None;
        }
        let area = panel.map_or(nav, |r| Region {
            x: r.x.min(nav.x),
            y: r.y.min(nav.y),
            w: (r.x + r.w).max(nav.x + nav.w) - r.x.min(nav.x),
            h: (r.y + r.h).max(nav.y + nav.h) - r.y.min(nav.y),
        });
        self.place_toolbar(nav, panel, area, scale, moving);
        self.show_input(select, bounds, redraw);
    }
}

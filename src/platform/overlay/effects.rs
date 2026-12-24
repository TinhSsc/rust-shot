use super::render;
use super::{
    Effects, HintCache, LabelCache, Overlay, PillCache, PublishedActive, PublishedPassive, PILL,
    PILL_TEXT,
};
use crate::platform::bitmap::Bitmap;
use crate::Region;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, UI::Shell::RemoveWindowSubclass, UI::WindowsAndMessaging::*,
};

pub(super) fn pill_pixels(
    pixels: &mut [u32],
    stride: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    fill: u32,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let rad = (h / 2).min(w / 2).max(1);
    let x1 = (x + w).min(stride as i32);
    let y1 = (y + h).min((pixels.len() / stride) as i32);
    let (cx_lo, cx_hi) = ((x + rad).min(x + w - rad), (x + rad).max(x + w - rad));
    let (cy_lo, cy_hi) = ((y + rad).min(y + h - rad), (y + rad).max(y + h - rad));
    for v in y.max(0)..y1 {
        for u in x.max(0)..x1 {
            let dx = u - u.clamp(cx_lo, cx_hi);
            let dy = v - v.clamp(cy_lo, cy_hi);
            if dx * dx + dy * dy <= rad * rad {
                pixels[v as usize * stride + u as usize] = fill;
            }
        }
    }
}

fn push_number(buf: &mut Vec<u16>, n: i32) {
    let mut digits = [0u16; 12];
    let mut len = 0;
    let mut v = n.max(0) as u32;
    if v == 0 {
        buf.push(b'0' as u16);
        return;
    }
    while v > 0 {
        digits[len] = (b'0' + (v % 10) as u8) as u16;
        len += 1;
        v /= 10;
    }
    while len > 0 {
        len -= 1;
        buf.push(digits[len]);
    }
}

fn encode_dimensions(buf: &mut Vec<u16>, w: i32, h: i32) {
    buf.clear();
    push_number(buf, w);
    buf.push(b' ' as u16);
    buf.push(0x00d7);
    buf.push(b' ' as u16);
    push_number(buf, h);
}

fn measure(dc: HDC, font: HFONT, buf: &[u16]) -> (i32, i32) {
    unsafe {
        let previous = SelectObject(dc, font);
        let mut size: SIZE = std::mem::zeroed();
        GetTextExtentPoint32W(dc, buf.as_ptr(), buf.len() as _, &mut size);
        SelectObject(dc, previous);
        (size.cx, size.cy)
    }
}

fn default_measure(dc: HDC, buf: &[u16]) -> (i32, i32) {
    unsafe {
        let mut size: SIZE = std::mem::zeroed();
        GetTextExtentPoint32W(dc, buf.as_ptr(), buf.len() as _, &mut size);
        (size.cx, size.cy)
    }
}

fn draw_active_text(
    dc: HDC,
    font: HFONT,
    scale: f32,
    layout: &render::ActiveLayout,
    pill: &[u16],
    hint: &[u16],
) {
    unsafe {
        let previous = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, PILL_TEXT);
        let pad_x = (10. * scale).round() as i32;
        let pad_y = (5. * scale).round() as i32;
        if let Some(p) = layout.pill {
            TextOutW(dc, p.x + pad_x, p.y + pad_y, pill.as_ptr(), pill.len() as _);
        }
        if let Some(h) = layout.hint {
            TextOutW(dc, h.x + pad_x, h.y + pad_y, hint.as_ptr(), hint.len() as _);
        }
        SelectObject(dc, previous);
    }
}

fn draw_label_text(dc: HDC, rect: Region, buf: &[u16]) {
    unsafe {
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, PILL_TEXT);
        TextOutW(dc, rect.x + 10, rect.y + 5, buf.as_ptr(), buf.len() as _);
    }
}

pub(super) fn publish_layered(
    hwnd: HWND,
    screen: Region,
    dc: HDC,
    opacity: u8,
    dirty: Option<Region>,
) -> bool {
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: opacity,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let dst = POINT {
        x: screen.x,
        y: screen.y,
    };
    let size = SIZE {
        cx: screen.w,
        cy: screen.h,
    };
    let src = POINT { x: 0, y: 0 };
    unsafe {
        if let Some(d) = dirty {
            let rect = RECT {
                left: d.x,
                top: d.y,
                right: d.x + d.w,
                bottom: d.y + d.h,
            };
            let info = UPDATELAYEREDWINDOWINFO {
                cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: &dst,
                psize: &size,
                hdcSrc: dc,
                pptSrc: &src,
                crKey: 0,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: &rect,
            };
            UpdateLayeredWindowIndirect(hwnd, &info) != 0
        } else {
            UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &dst,
                &size,
                dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
        }
    }
}

#[cfg(test)]
pub(super) fn active_unchanged(
    published: Option<&PublishedActive>,
    selection: Option<Region>,
    dragging: bool,
    phase: usize,
    opacity: u8,
    hint_on: bool,
    hint_text: &str,
) -> bool {
    active_unchanged_multi(
        published,
        selection,
        &[],
        dragging,
        phase,
        opacity,
        hint_on,
        hint_text,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn active_unchanged_multi(
    published: Option<&PublishedActive>,
    selection: Option<Region>,
    others: &[Region],
    dragging: bool,
    phase: usize,
    opacity: u8,
    hint_on: bool,
    hint_text: &str,
) -> bool {
    published.is_some_and(|p| {
        p.selection == selection
            && p.others == others
            && p.dragging == dragging
            && p.phase == phase
            && p.opacity == opacity
            && p.hint_on == hint_on
            && (!hint_on || p.hint_text == hint_text)
    })
}

/// The dim layer cuts a hole around the nav and panel. Those regions change
/// independently of the selection (drag, fold, panel open, width animation),
/// so a publish that only compares selection would leave a stale square hole.
pub(super) fn active_geometry_changed(
    published: Option<&PublishedActive>,
    nav: Region,
    panel: Option<Region>,
) -> bool {
    published.is_some_and(|p| p.layout.nav != nav || p.layout.panel != panel)
}
fn geometry_bounds(layout: &render::ActiveLayout) -> Region {
    let mut r = render::union(layout.bounds, layout.nav);
    if let Some(p) = layout.panel {
        r = render::union(r, p);
    }
    r
}
pub(super) fn active_dirty_bounds(
    published: &render::ActiveLayout,
    layout: &render::ActiveLayout,
    full: Region,
) -> Region {
    let bounds = render::union(published.bounds, layout.bounds);
    let geometry = render::union(geometry_bounds(published), geometry_bounds(layout));
    render::clip(render::expand(render::union(bounds, geometry), 2), full)
}
pub(super) fn passive_needs_publish(
    published: Option<&PublishedPassive>,
    valid: bool,
    fx: &Effects,
) -> bool {
    !valid || published.is_none_or(|p| p.fx != *fx)
}
impl Overlay {
    fn pill_extent(&mut self, r: Region) -> (i32, i32) {
        let font_px = (13. * self.scale).round().max(8.) as i32;
        if let Some(c) = &self.pill_cache {
            if c.w == r.w && c.h == r.h && c.font_px == font_px {
                return c.text;
            }
        }
        self.pill_font();
        encode_dimensions(&mut self.text_buf, r.w, r.h);
        let dc = self.canvas.dc;
        let size = measure(dc, self.font, &self.text_buf);
        self.pill_cache = Some(PillCache {
            w: r.w,
            h: r.h,
            font_px,
            text: size,
        });
        size
    }

    fn hint_extent(&mut self, text: &str) -> (i32, i32) {
        let font_px = (13. * self.scale).round().max(8.) as i32;
        if let Some(c) = &self.hint_cache {
            if c.text == text && c.font_px == font_px {
                return c.size;
            }
        }
        self.pill_font();
        self.hint_buf.clear();
        self.hint_buf.extend(text.encode_utf16());
        let dc = self.canvas.dc;
        let size = measure(dc, self.font, &self.hint_buf);
        self.hint_cache = Some(HintCache {
            text: text.to_owned(),
            font_px,
            size,
        });
        size
    }

    fn label_extent(&mut self, text: &str, dc: HDC) -> (i32, i32) {
        if let Some(c) = &self.label_cache {
            if c.text == text {
                return c.size;
            }
        }
        self.label_buf.clear();
        self.label_buf.extend(text.encode_utf16());
        let size = default_measure(dc, &self.label_buf);
        self.label_cache = Some(LabelCache {
            text: text.to_owned(),
            size,
        });
        size
    }

    fn build_active_layout(
        &mut self,
        selection: Option<Region>,
        others: &[Region],
        hint_on: bool,
    ) -> render::ActiveLayout {
        let mut pill_extent = None;
        if let Some(global) = selection {
            let r = render::local(self.screen, global);
            pill_extent = Some(self.pill_extent(r));
        }
        let mut hint_extent = None;
        if hint_on {
            let text = std::mem::take(&mut self.wanted_hint_text);
            hint_extent = Some(self.hint_extent(&text));
            self.wanted_hint_text = text;
        }
        let mut layout = render::active_layout_multi(
            self.screen,
            selection,
            others,
            self.scale,
            pill_extent,
            hint_extent,
        );
        if let Some((nav, panel, _, _, _)) = self.layout {
            layout.nav = render::local(self.screen, nav);
            layout.panel = panel.map(|p| render::local(self.screen, p));
        }
        layout
    }
    #[allow(clippy::too_many_arguments)]
    fn record_active(
        &mut self,
        selection: Option<Region>,
        others: &[Region],
        dragging: bool,
        phase: usize,
        opacity: u8,
        hint_on: bool,
        layout: render::ActiveLayout,
    ) {
        self.last = selection;
        let hint_text = if hint_on {
            self.wanted_hint_text.clone()
        } else {
            String::new()
        };
        self.published_active = Some(PublishedActive {
            selection,
            others: others.to_vec(),
            dragging,
            phase,
            opacity,
            hint_on,
            hint_text,
            layout,
        });
    }
    fn active_dirty(
        &self,
        layout: &render::ActiveLayout,
        dragging: bool,
        opacity: u8,
        full: Region,
    ) -> (Region, bool) {
        let published = self.published_active.as_ref();
        let dirty_full = !self.active_valid
            || published.is_none_or(|p| p.dragging != dragging || p.opacity != opacity);
        if dirty_full {
            (full, true)
        } else {
            (
                active_dirty_bounds(&published.unwrap().layout, layout, full),
                false,
            )
        }
    }
    fn commit_active(&mut self) {
        if !self.visible {
            return;
        }
        let selection = self.wanted_selection;
        let others = self.wanted_others.clone();
        let dragging = self.fx.dragging;
        let phase = if dragging { self.fx.phase } else { 0 };
        let opacity = self.fx.opacity;
        let hint_on = self.wanted_hint_on && selection.is_some();
        let (nav, panel) = self
            .layout
            .map_or((render::empty(), None), |(n, p, _, _, _)| {
                (
                    render::local(self.screen, n),
                    p.map(|r| render::local(self.screen, r)),
                )
            });
        if active_unchanged_multi(
            self.published_active.as_ref(),
            selection,
            &others,
            dragging,
            phase,
            opacity,
            hint_on,
            &self.wanted_hint_text,
        ) && !active_geometry_changed(self.published_active.as_ref(), nav, panel)
        {
            return;
        }
        let full = render::full_local(self.screen);
        // Opacity is applied via SourceConstantAlpha on publish, so an opacity
        // change alone needs no pixel redraw — only a full-window re-publish.
        let opacity_only = self.active_valid
            && self.published_active.as_ref().is_some_and(|p| {
                p.opacity != opacity
                    && p.dragging == dragging
                    && p.phase == phase
                    && p.selection == selection
                    && p.others == others
                    && p.hint_on == hint_on
                    && (!hint_on || p.hint_text == self.wanted_hint_text)
            })
            && !active_geometry_changed(self.published_active.as_ref(), nav, panel);
        if opacity_only {
            let layout = self.published_active.as_ref().unwrap().layout.clone();
            let ok = publish_layered(self.input.0, self.screen, self.canvas.dc, opacity, None);
            if ok {
                self.record_active(
                    selection, &others, dragging, phase, opacity, hint_on, layout,
                );
            } else {
                self.active_valid = false;
            }
            return;
        }
        let layout = self.build_active_layout(selection, &others, hint_on);
        let (dirty, dirty_full) = self.active_dirty(&layout, dragging, opacity, full);
        if !dirty_full && render::is_empty(dirty) {
            self.record_active(
                selection, &others, dragging, phase, opacity, hint_on, layout,
            );
            return;
        }
        {
            let stride = self.screen.w as usize;
            let pixels = self.canvas.pixels();
            render::active_pixels(pixels, stride, self.scale, &layout, dragging, phase, dirty);
            render::active_pills(pixels, stride, &layout);
        }
        let dc = self.canvas.dc;
        let font = self.pill_font();
        draw_active_text(
            dc,
            font,
            self.scale,
            &layout,
            &self.text_buf,
            &self.hint_buf,
        );
        let full_dirty = dirty == full;
        let ok = publish_layered(
            self.input.0,
            self.screen,
            dc,
            opacity,
            if full_dirty { None } else { Some(dirty) },
        );
        if ok {
            self.active_valid = true;
            self.record_active(
                selection, &others, dragging, phase, opacity, hint_on, layout,
            );
        } else {
            self.active_valid = false;
        }
    }

    fn commit_passive(&mut self) {
        let visible = self.excluded
            && (self.fx.flash.is_some() || self.fx.recording.is_some() || self.fx.fade.is_some());
        if !visible {
            if self.passive_on {
                self.passive.hide();
                self.passive_on = false;
            }
            self.published_passive = None;
            self.passive_valid = false;
            return;
        }
        if !passive_needs_publish(
            self.published_passive.as_ref(),
            self.passive_valid,
            &self.fx,
        ) {
            return;
        }
        // Pure fade-out: bake the full-strength dim mask once per (area, screen)
        // and drive the 180ms fade with SourceConstantAlpha. This avoids two
        // full-DIB pixel fills on every frame of the animation.
        if let Some((area, opacity)) = self.fx.fade {
            if self.fx.flash.is_none() && self.fx.recording.is_none() {
                if self.fade_canvas.is_none() {
                    if let Ok(bitmap) = Bitmap::new(self.screen.w, self.screen.h) {
                        self.fade_canvas = Some(bitmap);
                        self.fade_base = None;
                    } else {
                        return;
                    }
                }
                let key = (area, self.screen);
                if self.fade_base != Some(key) {
                    let canvas = self.fade_canvas.as_mut().unwrap();
                    canvas.pixels().fill(crate::core::theme::native::MASK_DIM);
                    if let Some(r) = area {
                        let stride = self.screen.w as usize;
                        crate::platform::mask::flash(
                            canvas.pixels(),
                            stride,
                            render::local(self.screen, r),
                            0,
                        );
                    }
                    self.fade_base = Some(key);
                }
                let dc = self.fade_canvas.as_ref().unwrap().dc;
                let ok = publish_layered(self.passive.0, self.screen, dc, opacity, None);
                if ok {
                    if !self.passive_on {
                        self.passive.show(self.toolbar, self.screen);
                        self.passive_on = true;
                    }
                    self.passive_valid = true;
                    self.published_passive = Some(PublishedPassive {
                        fx: self.fx.clone(),
                        bounds: render::full_local(self.screen),
                    });
                } else {
                    self.passive_valid = false;
                    self.fade_base = None;
                }
                return;
            }
        }
        if self.passive_canvas.is_none() {
            if let Ok(bitmap) = Bitmap::new(self.screen.w, self.screen.h) {
                self.passive_canvas = Some(bitmap);
                self.passive_valid = false;
            } else {
                return;
            }
        }
        let full = render::full_local(self.screen);
        let label_text = self
            .fx
            .recording
            .as_ref()
            .and_then(|(_, _, label, _)| (!label.is_empty()).then(|| label.clone()));
        let label_rect = if let Some(text) = &label_text {
            let dc = self.passive_canvas.as_ref().unwrap().dc;
            let extent = self.label_extent(text, dc);
            let local = render::local(self.screen, self.fx.recording.as_ref().unwrap().0);
            Some(render::label_rect(self.screen, local, extent))
        } else {
            None
        };
        let bounds =
            render::passive_bounds(self.screen, &self.fx, label_rect, label_text.is_some());
        let dirty_full = !self.passive_valid
            || self
                .published_passive
                .as_ref()
                .is_none_or(|p| p.fx.fade.is_some() || self.fx.fade.is_some());
        let dirty = if dirty_full {
            full
        } else {
            render::union(self.published_passive.as_ref().unwrap().bounds, bounds)
        };
        if render::is_empty(dirty) && !dirty_full {
            if !self.passive_on {
                self.passive.show(self.toolbar, self.screen);
                self.passive_on = true;
            }
            self.published_passive = Some(PublishedPassive {
                fx: self.fx.clone(),
                bounds,
            });
            return;
        }
        {
            let canvas = self.passive_canvas.as_mut().unwrap();
            let stride = self.screen.w as usize;
            let pixels = canvas.pixels();
            render::passive_pixels(pixels, stride, self.screen, self.scale, &self.fx, dirty);
            if let Some(rect) = label_rect {
                pill_pixels(pixels, stride, rect.x, rect.y, rect.w, rect.h, PILL);
            }
        }
        let dc = self.passive_canvas.as_ref().unwrap().dc;
        if let Some(rect) = label_rect {
            draw_label_text(dc, rect, &self.label_buf);
        }
        let full_dirty = dirty == full;
        let ok = publish_layered(
            self.passive.0,
            self.screen,
            dc,
            255,
            if full_dirty { None } else { Some(dirty) },
        );
        if ok {
            if !self.passive_on {
                self.passive.show(self.toolbar, self.screen);
                self.passive_on = true;
            }
            self.passive_valid = true;
            self.published_passive = Some(PublishedPassive {
                fx: self.fx.clone(),
                bounds,
            });
        } else {
            self.passive_valid = false;
        }
    }

    pub fn effects(&mut self, fx: Effects) {
        self.fx = fx;
    }

    pub fn hint(&mut self, on: bool, text: &str) {
        if self.wanted_hint_on != on || self.wanted_hint_text != text {
            self.wanted_hint_on = on;
            self.wanted_hint_text.clear();
            self.wanted_hint_text.push_str(text);
        }
    }

    pub fn selection(&mut self, r: Option<Region>) {
        self.selections(r, &[]);
    }

    pub fn selections(&mut self, r: Option<Region>, others: &[Region]) {
        self.wanted_selection = r;
        if self.wanted_others != others {
            self.wanted_others.clear();
            self.wanted_others.extend_from_slice(others);
        }
    }

    pub fn commit(&mut self) {
        self.commit_active();
        self.commit_passive();
    }

    #[cfg(debug_assertions)]
    pub(crate) fn published_selection(&self) -> Option<Region> {
        self.last
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            RemoveWindowSubclass(self.input.0, Some(super::layer::mouse), 1);
            if !self.font.is_null() {
                DeleteObject(self.font);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::PILL;
    use super::pill_pixels;
    #[test]
    fn pill_pixels_fills_rounded_rect() {
        let mut buf = vec![0u32; 40 * 20];
        pill_pixels(&mut buf, 40, 5, 5, 30, 12, PILL);
        assert_eq!(buf[11 * 40 + 20], PILL, "centre filled");
        assert_eq!(buf[6 * 40 + 6], 0, "corner outside the radius stays clear");
        assert_eq!(buf[5 * 40 + 20], PILL, "top middle filled");
        assert_eq!(
            buf[11 * 40 + 5],
            PILL,
            "left middle sits on the radius edge"
        );
    }
}

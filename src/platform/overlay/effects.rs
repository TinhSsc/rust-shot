use super::layer::mouse;
use super::{Effects, Overlay, PILL, PILL_TEXT};
use crate::Region;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Shell::RemoveWindowSubclass, WindowsAndMessaging::*},
};
fn pill_pixels(pixels: &mut [u32], stride: usize, x: i32, y: i32, w: i32, h: i32, fill: u32) {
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
impl Overlay {
    pub(super) fn paint(&mut self, selection: Option<Region>) {
        let w = self.screen.w;
        let h = self.screen.h;
        let local = selection.map(|r| Region {
            x: r.x - self.screen.x,
            y: r.y - self.screen.y,
            ..r
        });
        if self.fx.dragging {
            self.canvas.pixels().fill(super::native::MASK_DIM);
            if let Some(r) = local {
                super::super::mask::flash(self.canvas.pixels(), w as usize, r, 1);
                super::super::mask::outline(
                    self.canvas.pixels(),
                    w as usize,
                    r,
                    super::native::MASK_EDGE,
                    Some(self.fx.phase),
                    self.scale,
                );
            }
        } else {
            super::super::mask::draw(self.canvas.pixels(), w as usize, local, self.scale);
            if let Some(r) = local {
                super::super::mask::outline(
                    self.canvas.pixels(),
                    w as usize,
                    r,
                    super::native::MASK_HANDLE,
                    None,
                    self.scale,
                );
            }
        }
        if let Some(r) = selection {
            let rx = r.x - self.screen.x;
            let ry = r.y - self.screen.y;
            let pad_x = (10. * self.scale).round() as i32;
            let pad_y = (5. * self.scale).round() as i32;
            let font = self.pill_font();
            unsafe {
                let dc = self.canvas.dc;
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, PILL_TEXT);
                let previous = SelectObject(dc, font);
                let text: Vec<u16> = format!("{} × {}", r.w, r.h).encode_utf16().collect();
                let mut size: SIZE = std::mem::zeroed();
                GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as _, &mut size);
                let pw = size.cx + 2 * pad_x;
                let ph = size.cy + 2 * pad_y;
                let lx = (rx + (8. * self.scale).round() as i32).clamp(0, (w - pw).max(0));
                let ly = if ry >= ph + 6 {
                    ry - ph - 6
                } else {
                    (ry + 6).min((h - ph).max(0))
                };
                pill_pixels(self.canvas.pixels(), w as usize, lx, ly, pw, ph, PILL);
                TextOutW(dc, lx + pad_x, ly + pad_y, text.as_ptr(), text.len() as _);
                if self.hint_on {
                    let ht: Vec<u16> = self.hint_text.encode_utf16().collect();
                    let mut hs: SIZE = std::mem::zeroed();
                    GetTextExtentPoint32W(dc, ht.as_ptr(), ht.len() as _, &mut hs);
                    let hw = hs.cx + 2 * pad_x;
                    let hh = hs.cy + 2 * pad_y;
                    let hx = (rx + r.w / 2 - hw / 2).clamp(0, (w - hw).max(0));
                    let hy =
                        (ry + r.h + (36. * self.scale).round() as i32).clamp(0, (h - hh).max(0));
                    pill_pixels(self.canvas.pixels(), w as usize, hx, hy, hw, hh, PILL);
                    TextOutW(dc, hx + pad_x, hy + pad_y, ht.as_ptr(), ht.len() as _);
                }
                SelectObject(dc, previous);
            }
        }
        if self.publish(self.input.0, self.fx.opacity.max(8)) {
            self.last = selection;
        }
    }
    fn publish(&self, hwnd: HWND, opacity: u8) -> bool {
        let w = self.screen.w;
        let h = self.screen.h;
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let origin = POINT { x: 0, y: 0 };
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &POINT {
                    x: self.screen.x,
                    y: self.screen.y,
                },
                &SIZE { cx: w, cy: h },
                self.canvas.dc,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
        }
    }
    pub fn effects(&mut self, fx: Effects, select: bool) {
        if self.fx == fx {
            return;
        }
        let changed = self.fx.dragging != fx.dragging
            || self.fx.phase != fx.phase
            || self.fx.opacity != fx.opacity;
        self.fx = fx;
        if select && changed {
            self.paint(self.last);
        }
        if !self.excluded
            || (self.fx.flash.is_none() && self.fx.recording.is_none() && self.fx.fade.is_none())
        {
            if self.passive_on {
                self.passive.hide();
                self.passive_on = false;
            }
            return;
        }
        let screen = self.screen;
        let local = |r: Region| Region {
            x: r.x - screen.x,
            y: r.y - screen.y,
            ..r
        };
        let w = screen.w as usize;
        let pixels = self.canvas.pixels();
        pixels.fill(0);
        if let Some((area, opacity)) = self.fx.fade {
            let dim = super::native::MASK_DIM;
            pixels.fill(((dim >> 24) * opacity as u32 / 255) << 24);
            if let Some(r) = area {
                super::super::mask::flash(pixels, w, local(r), 0);
            }
        }
        if let Some((r, alpha, edge)) = self.fx.flash {
            if alpha > 0 {
                super::super::mask::flash(pixels, w, local(r), alpha);
            }
            if edge > 0 {
                super::super::mask::outline(
                    pixels,
                    w,
                    local(r),
                    super::native::white(edge),
                    None,
                    self.scale,
                );
            }
        }
        if let Some((r, color, label, phase)) = &self.fx.recording {
            let r = local(*r);
            super::super::mask::outline(pixels, w, r, *color, *phase, self.scale);
            if !label.is_empty() {
                let dc = self.canvas.dc;
                let text = label.encode_utf16().collect::<Vec<_>>();
                unsafe {
                    let mut size: SIZE = std::mem::zeroed();
                    GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as _, &mut size);
                    let x = r.x.clamp(0, (screen.w - size.cx - 20).max(0));
                    let y = if r.y >= size.cy + 14 {
                        r.y - size.cy - 14
                    } else {
                        r.y + 4
                    }
                    .clamp(0, (screen.h - size.cy - 10).max(0));
                    pill_pixels(
                        self.canvas.pixels(),
                        w,
                        x,
                        y,
                        size.cx + 20,
                        size.cy + 10,
                        PILL,
                    );
                    SetBkMode(dc, TRANSPARENT as i32);
                    SetTextColor(dc, PILL_TEXT);
                    TextOutW(dc, x + 10, y + 5, text.as_ptr(), text.len() as _);
                }
            }
        }
        if self.publish(self.passive.0, 255) && !self.passive_on {
            self.passive.show(self.toolbar, screen);
            self.passive_on = true;
        }
    }
    pub fn hint(&mut self, on: bool, text: &str) {
        let changed = self.hint_on != on || self.hint_text != text;
        self.hint_on = on;
        self.hint_text = text.into();
        if changed {
            if let Some(r) = self.last {
                self.paint(Some(r));
            }
        }
    }
    pub fn selection(&mut self, r: Option<Region>) {
        if r != self.last {
            self.paint(r);
        }
    }
    #[cfg(debug_assertions)]
    pub(crate) fn published_selection(&self) -> Option<Region> {
        self.last
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            RemoveWindowSubclass(self.input.0, Some(mouse), 1);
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

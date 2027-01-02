use super::super::mask;
use super::effects::pill_pixels;
use super::{BorderDraw, Effects};
use crate::core::theme::native::{
    BORDER_DRAG, BORDER_OTHER, BORDER_SEL, MASK_DIM, MASK_HANDLE, PILL,
};
use crate::Region;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct ActiveLayout {
    pub selection: Option<Region>,
    pub others: [Option<Region>; 8],
    pub pill: Option<Region>,
    pub hint: Option<Region>,
    pub bounds: Region,
    pub nav: Region,
    pub panel: Option<Region>,
}
pub(super) fn empty() -> Region {
    Region {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }
}
pub(super) fn is_empty(r: Region) -> bool {
    r.w <= 0 || r.h <= 0
}
pub(super) fn union(a: Region, b: Region) -> Region {
    if is_empty(a) {
        return b;
    }
    if is_empty(b) {
        return a;
    }
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    Region {
        x,
        y,
        w: (a.x + a.w).max(b.x + b.w) - x,
        h: (a.y + a.h).max(b.y + b.h) - y,
    }
}
pub(super) fn expand(r: Region, d: i32) -> Region {
    if is_empty(r) {
        return r;
    }
    Region {
        x: r.x - d,
        y: r.y - d,
        w: r.w + 2 * d,
        h: r.h + 2 * d,
    }
}
pub(super) fn clip(r: Region, bounds: Region) -> Region {
    r.intersection(bounds).unwrap_or_else(empty)
}
pub(super) fn local(screen: Region, r: Region) -> Region {
    Region {
        x: r.x - screen.x,
        y: r.y - screen.y,
        ..r
    }
}
pub(super) fn full_local(screen: Region) -> Region {
    Region {
        x: 0,
        y: 0,
        w: screen.w,
        h: screen.h,
    }
}

#[cfg(test)]
pub(super) fn active_layout(
    screen: Region,
    selection: Option<Region>,
    scale: f32,
    pill_extent: Option<(i32, i32)>,
    hint_extent: Option<(i32, i32)>,
) -> ActiveLayout {
    active_layout_multi(screen, selection, &[], scale, pill_extent, hint_extent)
}

pub(super) fn active_layout_multi(
    screen: Region,
    selection: Option<Region>,
    others_global: &[Option<Region>],
    scale: f32,
    pill_extent: Option<(i32, i32)>,
    hint_extent: Option<(i32, i32)>,
) -> ActiveLayout {
    let full = full_local(screen);
    let Some(global) = selection else {
        return ActiveLayout::default();
    };
    let r = local(screen, global);
    let mut others = [None; 8];
    let mut slot = 0;
    for o in others_global.iter().flatten() {
        let local_o = local(screen, *o);
        if local_o != r && !is_empty(local_o) && slot < others.len() {
            others[slot] = Some(local_o);
            slot += 1;
        }
    }
    let mut out = ActiveLayout {
        selection: Some(r),
        others,
        ..Default::default()
    };
    let pad_x = (10. * scale).round() as i32;
    let pad_y = (5. * scale).round() as i32;
    if let Some((tw, th)) = pill_extent {
        let pw = tw + 2 * pad_x;
        let ph = th + 2 * pad_y;
        let lx = (r.x + (8. * scale).round() as i32).clamp(0, (screen.w - pw).max(0));
        let gap = (6. * scale).round() as i32;
        let ly = if r.y >= ph + gap {
            r.y - ph - gap
        } else {
            (r.y + gap).min((screen.h - ph).max(0))
        };
        out.pill = Some(Region {
            x: lx,
            y: ly,
            w: pw,
            h: ph,
        });
    }
    if let Some((hw_text, hh_text)) = hint_extent {
        let hw = hw_text + 2 * pad_x;
        let hh = hh_text + 2 * pad_y;
        let hx = (r.x + r.w / 2 - hw / 2).clamp(0, (screen.w - hw).max(0));
        let hy = (r.y + r.h + (36. * scale).round() as i32).clamp(0, (screen.h - hh).max(0));
        out.hint = Some(Region {
            x: hx,
            y: hy,
            w: hw,
            h: hh,
        });
    }
    let mut bounds = r;
    for o in others.iter().flatten() {
        bounds = union(bounds, *o);
    }
    if let Some(p) = out.pill {
        bounds = union(bounds, p);
    }
    if let Some(h) = out.hint {
        bounds = union(bounds, h);
    }
    out.bounds = clip(expand(bounds, 2), full);
    out
}

pub(super) fn active_pixels(
    pixels: &mut [u32],
    stride: usize,
    scale: f32,
    layout: &ActiveLayout,
    dragging: bool,
    handles: bool,
    dirty: Region,
) {
    if is_empty(dirty) {
        return;
    }
    let full = Region {
        x: 0,
        y: 0,
        w: stride as i32,
        h: (pixels.len() / stride) as i32,
    };
    // Full-screen selections only get a thin inner border: no dim mask, no
    // handles, no corner grips (the border already marks the whole monitor).
    let fullscreen = layout
        .selection
        .is_some_and(|sel| clip(sel, full) == full && sel.w >= full.w && sel.h >= full.h);
    if dragging {
        let height = (pixels.len() / stride) as i32;
        let top = dirty.y.max(0).min(height);
        let bottom = (dirty.y + dirty.h).clamp(0, height);
        let l = dirty.x.max(0).min(stride as i32) as usize;
        let r = (dirty.x + dirty.w).clamp(0, stride as i32) as usize;
        if r <= l {
            return;
        }
        if !fullscreen {
            for y in top..bottom {
                pixels[y as usize * stride + l..y as usize * stride + r].fill(MASK_DIM);
            }
        }
        if let Some(sel) = layout.selection {
            if let Some(part) = sel.intersection(dirty) {
                if !fullscreen {
                    mask::flash(pixels, stride, part, 1);
                }
            }
            mask::outline_clipped(pixels, stride, sel, BORDER_DRAG, true, scale, dirty);
        }
        for other in layout.others.iter().flatten() {
            mask::outline_clipped(pixels, stride, *other, BORDER_OTHER, false, scale, dirty);
        }
        cut_exclusions(pixels, stride, scale, layout, dirty);
    } else {
        if fullscreen {
            if let Some(sel) = layout.selection {
                mask::outline_clipped(pixels, stride, sel, BORDER_SEL, false, scale, dirty);
            }
        } else if dirty == full {
            mask::draw(pixels, stride, layout.selection, BORDER_SEL, scale);
            if let (Some(sel), true) = (layout.selection, handles) {
                mask::outline(pixels, stride, sel, MASK_HANDLE, false, scale);
            }
        } else {
            mask::draw_clipped(pixels, stride, layout.selection, BORDER_SEL, scale, dirty);
            if let (Some(sel), true) = (layout.selection, handles) {
                mask::outline_clipped(pixels, stride, sel, MASK_HANDLE, false, scale, dirty);
            }
        }
        for other in layout.others.iter().flatten() {
            mask::outline_clipped(pixels, stride, *other, BORDER_OTHER, false, scale, dirty);
        }
        cut_exclusions(pixels, stride, scale, layout, dirty);
    }
}

fn cut_exclusions(
    pixels: &mut [u32],
    stride: usize,
    scale: f32,
    layout: &ActiveLayout,
    dirty: Region,
) {
    if !is_empty(layout.nav) {
        mask::cut_rounded(pixels, stride, layout.nav, layout.nav.h as f32 * 0.5, dirty);
    }
    if let Some(panel) = layout.panel {
        let radius = crate::core::theme::PANEL_RADIUS * scale;
        mask::cut_rounded(pixels, stride, panel, radius, dirty);
    }
}

pub(super) fn active_pills(pixels: &mut [u32], stride: usize, layout: &ActiveLayout) {
    if let Some(p) = layout.pill {
        pill_pixels(pixels, stride, p.x, p.y, p.w, p.h, PILL);
    }
    if let Some(h) = layout.hint {
        pill_pixels(pixels, stride, h.x, h.y, h.w, h.h, PILL);
    }
}

pub(super) fn label_rect(screen: Region, r_local: Region, extent: (i32, i32)) -> Region {
    let (tw, th) = extent;
    let w = tw + 20;
    let h = th + 10;
    let x = r_local.x.clamp(0, (screen.w - w).max(0));
    let y = if r_local.y >= th + 14 {
        r_local.y - th - 14
    } else {
        r_local.y + 4
    }
    .clamp(0, (screen.h - h).max(0));
    Region { x, y, w, h }
}

pub(super) fn passive_bounds(
    screen: Region,
    fx: &Effects,
    label: Option<Region>,
    has_label: bool,
) -> Region {
    let full = full_local(screen);
    if fx.fade.is_some() {
        return full;
    }
    let mut bounds = empty();
    if let Some((r, alpha, edge)) = fx.flash {
        if alpha > 0 || edge > 0 {
            bounds = union(bounds, clip(local(screen, r), full));
        }
    }
    if let Some((r, _, _, _)) = &fx.recording {
        bounds = union(bounds, clip(local(screen, *r), full));
        if has_label {
            if let Some(p) = label {
                bounds = union(bounds, p);
            }
        }
    }
    clip(expand(bounds, 2), full)
}

pub(super) fn passive_pixels(
    pixels: &mut [u32],
    stride: usize,
    screen: Region,
    scale: f32,
    fx: &Effects,
    dirty: Region,
) {
    if is_empty(dirty) {
        return;
    }
    let full = full_local(screen);
    let clip = clip(dirty, full);
    if is_empty(clip) {
        return;
    }
    let dim = fx
        .fade
        .map(|(_, opacity)| ((MASK_DIM >> 24) * opacity as u32 / 255) << 24)
        .unwrap_or(0);
    let l = clip.x.max(0) as usize;
    let r = (clip.x + clip.w).clamp(0, stride as i32) as usize;
    if clip == full {
        pixels.fill(dim);
    } else {
        for y in clip.y.max(0)..(clip.y + clip.h) {
            pixels[y as usize * stride + l..y as usize * stride + r].fill(dim);
        }
    }
    if let Some((Some(area), _)) = fx.fade {
        mask::flash(pixels, stride, local(screen, area), 0);
    }
    if let Some((r, alpha, edge)) = fx.flash {
        let r = local(screen, r);
        if alpha > 0 {
            mask::flash_clipped(pixels, stride, r, alpha, clip);
        }
        if edge > 0 {
            mask::outline_clipped(
                pixels,
                stride,
                r,
                crate::core::theme::native::white(edge),
                false,
                scale,
                clip,
            );
        }
    }
    if let Some((r, color, _, style)) = &fx.recording {
        let r = local(screen, *r);
        mask::outline_clipped(
            pixels,
            stride,
            r,
            *color,
            *style == BorderDraw::Dashed,
            scale,
            clip,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_layout_keeps_other_regions_in_bounds() {
        let screen = Region {
            x: 0,
            y: 0,
            w: 800,
            h: 600,
        };
        let a = Region {
            x: 50,
            y: 60,
            w: 200,
            h: 100,
        };
        let b = Region {
            x: 500,
            y: 400,
            w: 200,
            h: 120,
        };
        let layout = active_layout_multi(screen, Some(a), &[Some(b)], 1.0, None, None);
        assert_eq!(layout.selection, Some(a));
        assert_eq!(layout.others[0], Some(b));
        assert!(layout.bounds.x <= 50 && layout.bounds.y <= 60);
        assert!(layout.bounds.x + layout.bounds.w >= 700);
        assert!(layout.bounds.y + layout.bounds.h >= 520);
    }
}

use crate::{
    core::theme::native::{
        MASK_CLEAR as CLEAR, MASK_DIM as DIM, MASK_HANDLE, MASK_KEYLINE as KEYLINE,
    },
    Region,
};

pub fn draw(pixels: &mut [u32], stride: usize, selection: Option<Region>, color: u32, scale: f32) {
    let full = Region {
        x: 0,
        y: 0,
        w: stride as i32,
        h: (pixels.len() / stride) as i32,
    };
    draw_clipped(pixels, stride, selection, color, scale, full);
}
fn fill_abs(row: &mut [u32], start: usize, end: usize, value: u32, a: usize, b: usize) {
    let s = start.max(a);
    let e = end.min(b);
    if s < e {
        row[s..e].fill(value);
    }
}
fn put_abs(row: &mut [u32], index: usize, value: u32, a: usize, b: usize) {
    if index >= a && index < b {
        row[index] = value;
    }
}
pub fn draw_clipped(
    pixels: &mut [u32],
    stride: usize,
    selection: Option<Region>,
    color: u32,
    scale: f32,
    clip: Region,
) {
    let height = pixels.len() / stride;
    let cx = clip.x.max(0).min(stride as i32) as usize;
    let cy = clip.y.max(0).min(height as i32) as usize;
    let cx2 = (clip.x + clip.w).clamp(0, stride as i32) as usize;
    let cy2 = (clip.y + clip.h).clamp(0, height as i32) as usize;
    if cx2 <= cx || cy2 <= cy {
        return;
    }
    for y in cy..cy2 {
        pixels[y * stride + cx..y * stride + cx2].fill(DIM);
    }
    let Some(r) = selection else { return };
    let left = r.x.max(0) as usize;
    let right = ((r.x + r.w).max(0) as usize).min(stride);
    let top = r.y.max(0) as usize;
    let bottom = ((r.y + r.h).max(0) as usize).min(height);
    if right <= left || bottom <= top {
        return;
    }
    // Fixed 1 physical px capture border: thin by design, independent of DPI.
    let line = 1usize;
    let grip = (7. * scale).round() as usize;
    let w = right - left;
    for y in top.max(cy)..bottom.min(cy2) {
        let row = &mut pixels[y * stride + left..y * stride + right];
        let a = cx.saturating_sub(left);
        let b = cx2.min(right).saturating_sub(left);
        if a >= b {
            continue;
        }
        let dy = (y - top).min(bottom - 1 - y);
        if dy == 0 {
            row[a..b].fill(KEYLINE);
        } else if dy <= line {
            row[a..b].fill(color);
        } else {
            row[a..b].fill(CLEAR);
            let edge = (line + 1).min(w);
            fill_abs(row, 0, edge, color, a, b);
            fill_abs(row, w - edge, w, color, a, b);
            put_abs(row, 0, KEYLINE, a, b);
            put_abs(row, w - 1, KEYLINE, a, b);
        }
        if dy < grip && w > grip * 3 && bottom - top > grip * 3 {
            let side = if dy < 3 * line { grip } else { 3 * line };
            fill_abs(row, 0, side, color, a, b);
            fill_abs(row, w - side, w, color, a, b);
        }
    }
    if has_room_for_handles(right - left, bottom - top, grip) {
        for x in [left, (left + right) / 2, right - 1] {
            for y in [top, (top + bottom) / 2, bottom - 1] {
                if x == (left + right) / 2 && y == (top + bottom) / 2 {
                    continue;
                }
                let radius = (2 * line).max(2);
                for v in y.saturating_sub(radius)..=(y + radius).min(height - 1) {
                    for u in x.saturating_sub(radius)..=(x + radius).min(stride - 1) {
                        if u < cx || u >= cx2 || v < cy || v >= cy2 {
                            continue;
                        }
                        pixels[v * stride + u] = MASK_HANDLE;
                    }
                }
            }
        }
    }
}
fn has_room_for_handles(w: usize, h: usize, grip: usize) -> bool {
    w > grip * 5 && h > grip * 5
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_frame_erases_previous_selection() {
        let edge = crate::core::theme::native::BORDER_SEL;
        let mut buf = vec![0; 100 * 80];
        draw(&mut buf, 100, None, edge, 1.);
        assert!(buf.iter().all(|&p| p == DIM));
        for n in 0..60 {
            draw(
                &mut buf,
                100,
                Region::between((n, 10), (n + 30, 50)),
                edge,
                1.25,
            );
            let row = &buf[3000..3100];
            assert!(row[..n as usize].iter().all(|&p| p == DIM));
            assert_eq!(row[n as usize + 1], edge);
            assert_eq!(row[n as usize + 10], CLEAR);
        }
        draw(
            &mut buf,
            100,
            Region::between((98, 78), (100, 80)),
            edge,
            2.,
        );
        draw(&mut buf, 100, None, edge, 1.);
        assert!(buf.iter().all(|&p| p == DIM));
    }
}

pub fn outline(dst: &mut [u32], stride: usize, r: Region, color: u32, dashed: bool, scale: f32) {
    let full = Region {
        x: 0,
        y: 0,
        w: stride as i32,
        h: (dst.len() / stride) as i32,
    };
    outline_clipped(dst, stride, r, color, dashed, scale, full);
}
pub fn outline_clipped(
    dst: &mut [u32],
    stride: usize,
    r: Region,
    color: u32,
    dashed: bool,
    scale: f32,
    clip: Region,
) {
    let width = 1i32;
    let length = (scale * 8.).round().max(2.) as usize;
    let height = (dst.len() / stride) as i32;
    let cx = clip.x.max(0);
    let cy = clip.y.max(0);
    let cx2 = (clip.x + clip.w).min(stride as i32);
    let cy2 = (clip.y + clip.h).min(height);
    let mut mark = |x: i32, y: i32, i: i32| {
        if x >= 0
            && x < stride as i32
            && y >= 0
            && y < height
            && x >= cx
            && x < cx2
            && y >= cy
            && y < cy2
        {
            dst[y as usize * stride + x as usize] =
                if !dashed || (i as usize) % (length * 2) < length {
                    color
                } else {
                    KEYLINE
                };
        }
    };
    // Capture borders are a fixed 1 physical px: they only delimit the area,
    // so thickness never scales with DPI and never animates.
    for t in 0..width.min(r.h).min(r.w) {
        for i in 0..r.w {
            mark(r.x + i, r.y + t, i);
            mark(r.x + r.w - i - 1, r.y + r.h - t - 1, r.w + r.h + i);
        }
        for i in 0..r.h {
            mark(r.x + r.w - 1 - t, r.y + i, r.w + i);
            mark(r.x + t, r.y + r.h - i - 1, 2 * r.w + r.h + i);
        }
    }
}
pub fn flash(dst: &mut [u32], stride: usize, r: Region, alpha: u8) {
    let full = Region {
        x: 0,
        y: 0,
        w: stride as i32,
        h: (dst.len() / stride) as i32,
    };
    flash_clipped(dst, stride, r, alpha, full);
}
pub fn flash_clipped(dst: &mut [u32], stride: usize, r: Region, alpha: u8, clip: Region) {
    let height = (dst.len() / stride) as i32;
    let l = r.x.max(clip.x).max(0).min(stride as i32) as usize;
    let right = (r.x + r.w).min(clip.x + clip.w).clamp(0, stride as i32) as usize;
    if right <= l {
        return;
    }
    let top = r.y.max(clip.y).max(0).min(height);
    let bottom = (r.y + r.h).min(clip.y + clip.h).clamp(0, height);
    for y in top..bottom {
        let offset = y as usize * stride;
        dst[offset + l..offset + right].fill(crate::core::theme::native::white(alpha));
    }
}
const BYTE_MASK: u32 = u8::MAX as u32;

pub fn cut_rounded(pixels: &mut [u32], stride: usize, r: Region, radius: f32, clip: Region) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let height = (pixels.len() / stride) as i32;
    let x0 = r.x.max(clip.x).max(0);
    let y0 = r.y.max(clip.y).max(0);
    let x1 = (r.x + r.w).min(clip.x + clip.w).min(stride as i32);
    let y1 = (r.y + r.h).min(clip.y + clip.h).min(height);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let hx = r.w as f32 * 0.5;
    let hy = r.h as f32 * 0.5;
    let rad = radius.clamp(0., hx.min(hy));
    let cx = r.x as f32 + hx;
    let cy = r.y as f32 + hy;
    let inside = |px: f32, py: f32| {
        let qx = (px - cx).abs() - (hx - rad);
        let qy = (py - cy).abs() - (hy - rad);
        qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) <= rad
    };
    for y in y0..y1 {
        let row = y as usize * stride;
        for x in x0..x1 {
            let idx = row + x as usize;
            let old = pixels[idx];
            let alpha = old >> 24;
            if alpha == 0 {
                continue;
            }
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let qx = (px - cx).abs() - (hx - rad);
            let qy = (py - cy).abs() - (hy - rad);
            let d = qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - rad;
            if d >= 0.75 {
                continue;
            }
            let cov = if d <= -0.75 {
                1.
            } else {
                let mut n = 0;
                for sy in 0..4 {
                    let py = y as f32 + (sy as f32 + 0.5) / 4.;
                    for sx in 0..4 {
                        let px = x as f32 + (sx as f32 + 0.5) / 4.;
                        if inside(px, py) {
                            n += 1;
                        }
                    }
                }
                n as f32 / 16.
            };
            if cov <= 0. {
                continue;
            }
            let f = 1. - cov;
            let b = ((old & BYTE_MASK) as f32 * f).round() as u32;
            let g = (((old >> 8) & BYTE_MASK) as f32 * f).round() as u32;
            let rr = (((old >> 16) & BYTE_MASK) as f32 * f).round() as u32;
            let a = ((alpha as f32) * f).round() as u32;
            pixels[idx] = (a << 24) | (rr << 16) | (g << 8) | b;
        }
    }
}
#[test]
fn flash_is_clipped_to_pixels() {
    let mut p = [0; 100];
    flash(
        &mut p,
        10,
        Region {
            x: -2,
            y: 4,
            w: 5,
            h: 3,
        },
        64,
    );
    assert_eq!(p.iter().filter(|v| **v != 0).count(), 9);
    assert_eq!(p[43], 0);
    assert_eq!(p[60], crate::core::theme::native::white(64));
}
#[test]
fn cut_rounded_clears_center_and_keeps_square_corner() {
    let mut p = vec![DIM; 40 * 30];
    let full = Region {
        x: 0,
        y: 0,
        w: 40,
        h: 30,
    };
    cut_rounded(
        &mut p,
        40,
        Region {
            x: 5,
            y: 5,
            w: 30,
            h: 20,
        },
        10.,
        full,
    );
    assert_eq!(p[15 * 40 + 20], 0, "center is cut out");
    assert_eq!(p[5 * 40 + 5], DIM, "square corner outside radius stays dim");
    assert_eq!(
        p[5 * 40 + 20],
        0,
        "top edge inside the rounded rect is cut out"
    );
    assert!(
        p[8 * 40 + 7] < DIM && p[8 * 40 + 7] > 0,
        "corner edge is softened"
    );
}

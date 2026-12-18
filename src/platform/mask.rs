use crate::{
    core::theme::native::{
        MASK_CLEAR as CLEAR, MASK_DIM as DIM, MASK_EDGE as EDGE, MASK_HANDLE,
        MASK_KEYLINE as KEYLINE,
    },
    Region,
};

pub fn draw(pixels: &mut [u32], stride: usize, selection: Option<Region>, scale: f32) {
    pixels.fill(DIM);
    let Some(r) = selection else { return };
    let left = r.x.max(0) as usize;
    let right = ((r.x + r.w).max(0) as usize).min(stride);
    let top = r.y.max(0) as usize;
    let bottom = ((r.y + r.h).max(0) as usize).min(pixels.len() / stride);
    if right <= left || bottom <= top {
        return;
    }
    let line = (scale * 0.75).round().max(1.) as usize;
    let grip = (7. * scale).round() as usize;
    for y in top..bottom {
        let row = &mut pixels[y * stride + left..y * stride + right];
        let dy = (y - top).min(bottom - 1 - y);
        let w = row.len();
        if dy == 0 {
            row.fill(KEYLINE);
        } else if dy <= line {
            row.fill(EDGE);
        } else {
            row.fill(CLEAR);
            let edge = (line + 1).min(w);
            row[..edge].fill(EDGE);
            row[w - edge..].fill(EDGE);
            row[0] = KEYLINE;
            row[w - 1] = KEYLINE;
        }
        if dy < grip && w > grip * 3 && bottom - top > grip * 3 {
            let side = if dy < 3 * line { grip } else { 3 * line };
            row[..side].fill(EDGE);
            row[w - side..].fill(EDGE);
        }
    }
    if has_room_for_handles(right - left, bottom - top, grip) {
        let height = pixels.len() / stride;
        for x in [left, (left + right) / 2, right - 1] {
            for y in [top, (top + bottom) / 2, bottom - 1] {
                if x == (left + right) / 2 && y == (top + bottom) / 2 {
                    continue;
                }
                let radius = (2 * line).max(2);
                for v in y.saturating_sub(radius)..=(y + radius).min(height - 1) {
                    for u in x.saturating_sub(radius)..=(x + radius).min(stride - 1) {
                        pixels[v * stride + u] = if u.abs_diff(x).max(v.abs_diff(y)) == radius {
                            MASK_HANDLE
                        } else {
                            EDGE
                        };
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
        let mut buf = vec![0; 100 * 80];
        draw(&mut buf, 100, None, 1.);
        assert!(buf.iter().all(|&p| p == DIM));
        for n in 0..60 {
            draw(&mut buf, 100, Region::between((n, 10), (n + 30, 50)), 1.25);
            let row = &buf[3000..3100];
            assert!(row[..n as usize].iter().all(|&p| p == DIM));
            assert_eq!(row[n as usize + 1], EDGE);
            assert_eq!(row[n as usize + 10], CLEAR);
        }
        draw(&mut buf, 100, Region::between((98, 78), (100, 80)), 2.);
        draw(&mut buf, 100, None, 1.);
        assert!(buf.iter().all(|&p| p == DIM));
    }
}

pub fn outline(
    dst: &mut [u32],
    stride: usize,
    r: Region,
    color: u32,
    phase: Option<usize>,
    scale: f32,
) {
    let width = (scale * 2.).round().max(1.) as i32;
    let length = (scale * 8.).round().max(2.) as usize;
    let height = (dst.len() / stride) as i32;
    let mut mark = |x: i32, y: i32, i: i32| {
        if x >= 0 && x < stride as i32 && y >= 0 && y < height {
            dst[y as usize * stride + x as usize] =
                if phase.is_none_or(|d| (i as usize + d) % (length * 2) < length) {
                    color
                } else {
                    KEYLINE
                };
        }
    };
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
    let height = (dst.len() / stride) as i32;
    let l = r.x.clamp(0, stride as i32) as usize;
    let right = (r.x + r.w).clamp(0, stride as i32) as usize;
    if right <= l {
        return;
    }
    for y in r.y.max(0)..(r.y + r.h).min(height) {
        let offset = y as usize * stride;
        dst[offset + l..offset + right].fill(crate::core::theme::native::white(alpha));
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

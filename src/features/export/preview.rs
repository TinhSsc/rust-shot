use super::compose::{self, Geometry};
use super::{Background, Composition};
use image::{imageops, imageops::FilterType, Rgba, RgbaImage};

pub fn render(
    source: &RgbaImage,
    output: (u32, u32),
    comp: &Composition,
    bg_image: Option<&RgbaImage>,
) -> RgbaImage {
    let (ow, oh) = (output.0.max(2), output.1.max(2));
    let src_size = (source.width().max(1), source.height().max(1));
    let g = compose::compute(src_size, output, comp);
    let mut canvas = RgbaImage::new(ow, oh);
    paint_background(&mut canvas, source, comp, bg_image);
    blit_scaled(&mut canvas, source, &g);
    canvas
}

fn paint_background(
    canvas: &mut RgbaImage,
    source: &RgbaImage,
    comp: &Composition,
    bg_image: Option<&RgbaImage>,
) {
    let (ow, oh) = canvas.dimensions();
    match &comp.background {
        Background::Blur { amount } => {
            let patch = cover_crop(source, ow, oh);
            let radius = (amount.clamp(0., 35.) / 3.0).round() as u32;
            let blurred = box_blur(&patch, radius);
            let resized = imageops::resize(&blurred, ow, oh, FilterType::Triangle);
            blit_scaled_at(canvas, &resized, 0, 0);
        }
        Background::Solid { color } => {
            for p in canvas.pixels_mut() {
                *p = Rgba([color[0], color[1], color[2], 255]);
            }
        }
        Background::Gradient { a, b } => {
            let denom = (ow + oh).max(1) as f32;
            for y in 0..oh {
                for x in 0..ow {
                    let t = (x + y) as f32 / denom;
                    let mix = |i: usize| {
                        (a[i] as f32 * (1.0 - t) + b[i] as f32 * t)
                            .round()
                            .clamp(0., 255.) as u8
                    };
                    canvas.put_pixel(x, y, Rgba([mix(0), mix(1), mix(2), 255]));
                }
            }
        }
        Background::Image { .. } => {
            if let Some(img) = bg_image {
                let patch = cover_crop(img, ow, oh);
                blit_scaled_at(canvas, &patch, 0, 0);
            } else {
                for p in canvas.pixels_mut() {
                    *p = Rgba([0, 0, 0, 255]);
                }
            }
        }
        Background::Transparent => {
            for p in canvas.pixels_mut() {
                *p = Rgba([0, 0, 0, 0]);
            }
        }
    }
}

fn blit_scaled(canvas: &mut RgbaImage, source: &RgbaImage, g: &Geometry) {
    let scaled = imageops::resize(
        source,
        g.draw_w.max(1),
        g.draw_h.max(1),
        FilterType::Triangle,
    );
    blit_scaled_at(canvas, &scaled, g.x, g.y);
}

fn blit_scaled_at(canvas: &mut RgbaImage, img: &RgbaImage, x: i32, y: i32) {
    let (cw, ch) = canvas.dimensions();
    let (iw, ih) = img.dimensions();
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + iw as i32).min(cw as i32);
    let y1 = (y + ih as i32).min(ch as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    for cy in y0..y1 {
        for cx in x0..x1 {
            let sx = (cx - x) as u32;
            let sy = (cy - y) as u32;
            let p = *img.get_pixel(sx.min(iw - 1), sy.min(ih - 1));
            canvas.put_pixel(cx as u32, cy as u32, p);
        }
    }
}

fn cover_crop(source: &RgbaImage, tw: u32, th: u32) -> RgbaImage {
    let (sw, sh) = source.dimensions();
    let target_r = tw as f64 / th.max(1) as f64;
    let src_r = sw as f64 / sh.max(1) as f64;
    let (cw, ch) = if src_r > target_r {
        (((sh as f64 * target_r).round() as u32).clamp(2, sw), sh)
    } else {
        (sw, ((sw as f64 / target_r).round() as u32).clamp(2, sh))
    };
    let cx = (sw - cw) / 2;
    let cy = (sh - ch) / 2;
    let patch = imageops::crop_imm(source, cx, cy, cw, ch).to_image();
    imageops::resize(&patch, tw.max(2), th.max(2), FilterType::Triangle)
}

/// Separable box blur with prefix sums: O(W*H) instead of O(W*H*R), preserving
/// the naive convolution's clamped-coordinate border (`[i-r, i+r]` with every
/// out-of-range sample clamped to the first/last pixel).
fn blur_pass(src: &[[f32; 3]], w: usize, h: usize, r: i64, horizontal: bool) -> Vec<[f32; 3]> {
    let mut dst = vec![[0f32; 3]; w * h];
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let idx = |line: usize, i: usize| {
        if horizontal {
            line * w + i
        } else {
            i * w + line
        }
    };
    let n = (2 * r + 1) as f64;
    let last = len as i64 - 1;
    // f64 prefix sums avoid catastrophic cancellation in `b - a` when the
    // window sits on a large accumulated sum (f32 could land one ULP below an
    // integer and truncate down in the naive-convolution comparison).
    let mut prefix = vec![[0f64; 3]; len + 1];
    for line in 0..lines {
        prefix[0] = [0.; 3];
        for i in 0..len {
            let p = src[idx(line, i)];
            let prev = prefix[i];
            prefix[i + 1] = [
                prev[0] + p[0] as f64,
                prev[1] + p[1] as f64,
                prev[2] + p[2] as f64,
            ];
        }
        let first_px = src[idx(line, 0)];
        let last_px = src[idx(line, len - 1)];
        for i in 0..len {
            let i64 = i as i64;
            let lo = (i64 - r).max(0) as usize;
            let hi = (i64 + r).min(last) as usize;
            let a = prefix[lo];
            let b = prefix[hi + 1];
            let left_edge = (r - i64).max(0) as f64;
            let right_edge = (i64 + r - last).max(0) as f64;
            let out = |c: usize| {
                ((b[c] - a[c] + left_edge * first_px[c] as f64 + right_edge * last_px[c] as f64)
                    / n) as f32
            };
            dst[idx(line, i)] = [out(0), out(1), out(2)];
        }
    }
    dst
}

pub fn box_blur(image: &RgbaImage, radius: u32) -> RgbaImage {
    if radius == 0 {
        return image.clone();
    }
    let (w, h) = image.dimensions();
    let w = w as usize;
    let h = h as usize;
    let src: Vec<[f32; 3]> = image
        .pixels()
        .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
        .collect();
    let r = radius as i64;
    let horiz = blur_pass(&src, w, h, r, true);
    let dst = blur_pass(&horiz, w, h, r, false);
    RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let p = dst[(y as usize) * w + x as usize];
        Rgba([p[0] as u8, p[1] as u8, p[2] as u8, 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::export::{Background, Composition, FrameLayout};

    fn comp(layout: FrameLayout, bg: Background) -> Composition {
        Composition {
            layout,
            zoom: 1.0,
            offset: [0.0, 0.0],
            background: bg,
            snap: true,
            ..Default::default()
        }
    }

    fn split_source() -> RgbaImage {
        RgbaImage::from_fn(320, 180, |x, _| {
            if x < 160 {
                Rgba([220, 40, 40, 255])
            } else {
                Rgba([40, 60, 220, 255])
            }
        })
    }

    #[test]
    fn contain_keeps_the_whole_frame_and_pads() {
        let src = split_source();
        let out = render(
            &src,
            (90, 160),
            &comp(
                FrameLayout::Contain,
                Background::Solid {
                    color: [255, 255, 255],
                },
            ),
            None,
        );
        assert_eq!(out.dimensions(), (90, 160));
        assert_eq!(out.get_pixel(0, 0), &Rgba([255, 255, 255, 255]));
        assert_eq!(out.get_pixel(89, 159), &Rgba([255, 255, 255, 255]));
        let centre = out.get_pixel(45, 80);
        assert!(centre[0] > 150 || centre[2] > 150, "{centre:?}");
    }

    #[test]
    fn fill_covers_and_crops() {
        let src = split_source();
        let out = render(
            &src,
            (90, 160),
            &comp(FrameLayout::Fill, Background::Solid { color: [0, 0, 0] }),
            None,
        );
        assert_eq!(out.dimensions(), (90, 160));
        let corner = out.get_pixel(1, 1);
        assert!(corner[0] > 120 || corner[2] > 120, "{corner:?}");
    }

    #[test]
    fn blur_fills_the_background_and_keeps_a_sharp_centre() {
        let src = split_source();
        let out = render(
            &src,
            (90, 160),
            &comp(FrameLayout::Contain, Background::Blur { amount: 12. }),
            None,
        );
        let corner = out.get_pixel(1, 1);
        assert_ne!(corner, &Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn gradient_and_transparent_fill() {
        let src = split_source();
        let g = render(
            &src,
            (64, 64),
            &comp(
                FrameLayout::Fill,
                Background::Gradient {
                    a: [10, 20, 30],
                    b: [200, 100, 50],
                },
            ),
            None,
        );
        assert_ne!(g.get_pixel(0, 0), g.get_pixel(63, 63));
        let t = render(
            &src,
            (64, 64),
            &Composition {
                layout: FrameLayout::Free,
                zoom: 0.3,
                offset: [0.0, 0.0],
                background: Background::Transparent,
                snap: true,
                ..Default::default()
            },
            None,
        );
        assert_eq!(t.get_pixel(0, 0)[3], 0, "transparent canvas stays clear");
        assert_eq!(t.get_pixel(32, 32)[3], 255, "video stays opaque");
    }

    #[test]
    fn video_fully_outside_is_background_only() {
        let src = split_source();
        let mut c = comp(FrameLayout::Free, Background::Solid { color: [7, 8, 9] });
        c.zoom = 1.0;
        c.offset = [-3.0, 0.0];
        let out = render(&src, (90, 160), &c, None);
        assert_eq!(out.get_pixel(45, 80), &Rgba([7, 8, 9, 255]));
    }

    #[test]
    fn box_blur_matches_naive_clamped_convolution() {
        let img = RgbaImage::from_fn(9, 7, |x, y| {
            Rgba([
                (x * 23 + y * 11) as u8,
                (x * 7 + y * 31) as u8,
                (y * 19) as u8,
                255,
            ])
        });
        let out = box_blur(&img, 2);
        let r = 2i64;
        // Naive separable convolution with clamped coordinates, matching the
        // original two-pass definition (sum then divide by window size per pass).
        let mut horiz = [[0f32; 3]; 63];
        for y in 0..7i64 {
            for x in 0..9i64 {
                let mut sum = [0f32; 3];
                for k in -r..=r {
                    let xx = (x + k).clamp(0, 8);
                    let p = img.get_pixel(xx as u32, y as u32);
                    for c in 0..3 {
                        sum[c] += p[c] as f32;
                    }
                }
                horiz[(y * 9 + x) as usize] = [sum[0] / 5., sum[1] / 5., sum[2] / 5.];
            }
        }
        for y in 0..7i64 {
            for x in 0..9i64 {
                let mut sum = [0f32; 3];
                for k in -r..=r {
                    let yy = (y + k).clamp(0, 6);
                    let p = horiz[(yy * 9 + x) as usize];
                    for c in 0..3 {
                        sum[c] += p[c];
                    }
                }
                let expected = [
                    (sum[0] / 5.) as u8,
                    (sum[1] / 5.) as u8,
                    (sum[2] / 5.) as u8,
                ];
                let got = out.get_pixel(x as u32, y as u32);
                assert_eq!([got[0], got[1], got[2]], expected, "pixel ({x},{y})");
            }
        }
    }

    #[test]
    fn box_blur_smooths_a_hard_edge() {
        let img = RgbaImage::from_fn(40, 8, |x, _| {
            if x < 20 {
                Rgba([0, 0, 0, 255])
            } else {
                Rgba([255, 255, 255, 255])
            }
        });
        let out = box_blur(&img, 3);
        for x in 17..23 {
            let p = out.get_pixel(x, 4);
            assert!(p[0] > 0 && p[0] < 255, "x {x} {p:?}");
        }
        assert_eq!(out.get_pixel(0, 4)[0], 0);
        assert_eq!(out.get_pixel(39, 4)[0], 255);
    }
}

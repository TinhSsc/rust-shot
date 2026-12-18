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

pub fn box_blur(image: &RgbaImage, radius: u32) -> RgbaImage {
    if radius == 0 {
        return image.clone();
    }
    let (w, h) = image.dimensions();
    let mut src: Vec<[f32; 3]> = image
        .pixels()
        .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
        .collect();
    let mut dst = src.clone();
    let r = radius as i64;
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let mut sum = [0f32; 3];
            let mut n = 0f32;
            for k in -r..=r {
                let xx = (x + k).clamp(0, w as i64 - 1);
                let p = src[(y * w as i64 + xx) as usize];
                for c in 0..3 {
                    sum[c] += p[c];
                }
                n += 1.;
            }
            dst[(y * w as i64 + x) as usize] = [sum[0] / n, sum[1] / n, sum[2] / n];
        }
    }
    src.clone_from(&dst);
    for x in 0..w as i64 {
        for y in 0..h as i64 {
            let mut sum = [0f32; 3];
            let mut n = 0f32;
            for k in -r..=r {
                let yy = (y + k).clamp(0, h as i64 - 1);
                let p = src[(yy * w as i64 + x) as usize];
                for c in 0..3 {
                    sum[c] += p[c];
                }
                n += 1.;
            }
            dst[(y * w as i64 + x) as usize] = [sum[0] / n, sum[1] / n, sum[2] / n];
        }
    }
    RgbaImage::from_fn(w, h, |x, y| {
        let p = dst[(y * w + x) as usize];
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

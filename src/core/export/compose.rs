use super::{Background, Codec, Composition, Container, FrameLayout};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub draw_w: u32,
    pub draw_h: u32,
    pub x: i32,
    pub y: i32,
    pub visible: Option<[i32; 4]>,
    pub scale: f64,
}

fn even(v: f64) -> u32 {
    let n = v.round().max(1.0) as i64;
    (n & !1).max(2) as u32
}

pub fn resolve_transform(
    comp: &Composition,
    source: (u32, u32),
    output: (u32, u32),
) -> (f32, [f32; 2]) {
    let (w, h) = (source.0.max(1) as f64, source.1.max(1) as f64);
    let (ow, oh) = (output.0.max(2) as f64, output.1.max(2) as f64);
    let base = w.min(h * (ow / oh));
    match comp.layout {
        FrameLayout::Free => (
            comp.zoom.clamp(0.05, 5.0),
            [
                comp.offset[0].clamp(-100., 100.),
                comp.offset[1].clamp(-100., 100.),
            ],
        ),
        FrameLayout::Fill => (1.0, [0.0, 0.0]),
        layout => {
            let scale = (ow / w).min(oh / h);
            let z = (scale * base / ow) as f32;
            let dh = h * scale;
            let off_y = match layout {
                FrameLayout::Top => ((dh / oh) - 1.0) / 2.0,
                FrameLayout::Bottom => (1.0 - (dh / oh)) / 2.0,
                _ => 0.0,
            };
            (z.clamp(0.05, 5.0), [0.0, off_y as f32])
        }
    }
}

pub fn layout_zoom(layout: FrameLayout, source: (u32, u32), output: (u32, u32)) -> (f32, [f32; 2]) {
    let comp = Composition {
        layout,
        ..Default::default()
    };
    resolve_transform(&comp, source, output)
}

pub fn apply_layout(
    comp: &mut Composition,
    layout: FrameLayout,
    source: (u32, u32),
    output: (u32, u32),
) {
    let (z, off) = layout_zoom(layout, source, output);
    comp.layout = layout;
    if layout != FrameLayout::Free {
        comp.zoom = z;
        comp.offset = off;
    }
    comp.sanitize();
}

pub fn compute(source: (u32, u32), output: (u32, u32), comp: &Composition) -> Geometry {
    let (w, h) = (source.0.max(1) as f64, source.1.max(1) as f64);
    let (ow, oh) = (output.0.max(2) as f64, output.1.max(2) as f64);
    let base = w.min(h * (ow / oh));
    let (z, off) = resolve_transform(comp, source, output);
    let canvas_w = (base / z as f64).max(1.0);
    let scale = ow / canvas_w;
    let draw_w = even(w * scale);
    let draw_h = even(h * scale);
    let cx = ow / 2.0 + off[0] as f64 * ow;
    let cy = oh / 2.0 + off[1] as f64 * oh;
    let x = (cx - draw_w as f64 / 2.0).round() as i32;
    let y = (cy - draw_h as f64 / 2.0).round() as i32;
    let vx = x.max(0);
    let vy = y.max(0);
    let vw = (x + draw_w as i32).min(ow as i32) - vx;
    let vh = (y + draw_h as i32).min(oh as i32) - vy;
    let visible = if vw > 0 && vh > 0 {
        Some([vx, vy, vw, vh])
    } else {
        None
    };
    Geometry {
        draw_w,
        draw_h,
        x,
        y,
        visible,
        scale,
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("0x{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

pub fn background_inputs(comp: &Composition, output: (u32, u32), fps: u32) -> Vec<Vec<String>> {
    let (w, h) = (output.0.max(2), output.1.max(2));
    match &comp.background {
        Background::Blur { .. } | Background::Transparent => Vec::new(),
        Background::Solid { color } => vec![vec![
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            format!("color=c={}:s={w}x{h}:r={fps}", hex(*color)),
        ]],
        Background::Gradient { a, b } => vec![vec![
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            format!(
                "gradients=s={w}x{h}:c0={}:c1={}:x0=0:y0=0:x1={w}:y1={h}:r={fps}",
                hex(*a),
                hex(*b)
            ),
        ]],
        Background::Image { path } => vec![vec![
            "-loop".into(),
            "1".into(),
            "-i".into(),
            path.display().to_string(),
        ]],
    }
}

pub fn filter_complex(
    comp: &Composition,
    source: (u32, u32),
    output: (u32, u32),
    fps: u32,
) -> String {
    let (ow, oh) = (output.0.max(2), output.1.max(2));
    let g = compute(source, output, comp);
    let alpha = comp.background.is_transparent();
    let mut parts: Vec<String> = Vec::new();

    match &comp.background {
        Background::Blur { .. } => {
            let blur = comp.background.blur_amount().round().max(0.5);
            parts.push(format!(
                "[0:v]scale={ow}:{oh}:force_original_aspect_ratio=increase,crop={ow}:{oh},boxblur={blur}:2,setsar=1[bg]"
            ));
        }
        Background::Solid { .. } | Background::Gradient { .. } => {
            parts.push(format!(
                "[1:v]scale={ow}:{oh},setsar=1,setpts=PTS-STARTPTS[bg]"
            ));
        }
        Background::Image { .. } => {
            parts.push(format!(
                "[1:v]scale={ow}:{oh}:force_original_aspect_ratio=increase,crop={ow}:{oh},setsar=1,setpts=PTS-STARTPTS[bg]"
            ));
        }
        Background::Transparent => {
            parts.push(format!(
                "[0:v]scale={ow}:{oh},format=rgba,colorchannelmixer=aa=0,setsar=1[bg]"
            ));
        }
    }

    let _ = fps;
    let fg_fmt = if alpha { ",format=yuva420p" } else { "" };
    parts.push(format!(
        "[0:v]scale={}:{}:flags={},setsar=1{fg_fmt}[fg]",
        g.draw_w,
        g.draw_h,
        comp.scale.name()
    ));

    let pix = if alpha { "yuva420p" } else { "yuv420p" };
    let bg = "[bg]";
    let ovfmt = ":format=auto";
    parts.push(format!(
        "{bg}[fg]overlay=x={}:y={}{ovfmt}:shortest=1,format={pix}[out]",
        g.x, g.y
    ));
    parts.join(";")
}

pub fn alpha_supported(container: Container, codec: Codec) -> bool {
    matches!((container, codec), (Container::Webm, Codec::Vp9))
}

pub fn background_image_ok(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::export::{Background, Codec, Composition, Container, FrameLayout};

    fn comp(layout: FrameLayout, zoom: f32, offset: [f32; 2]) -> Composition {
        Composition {
            layout,
            offset,
            zoom,
            background: Background::Solid { color: [0, 0, 0] },
            snap: true,
            ..Default::default()
        }
    }

    #[test]
    fn fill_is_zoom_one_and_covers() {
        let g = compute(
            (1920, 1080),
            (1920, 1080),
            &comp(FrameLayout::Fill, 1.0, [0.0, 0.0]),
        );
        assert_eq!((g.draw_w, g.draw_h), (1920, 1080));
        assert_eq!((g.x, g.y), (0, 0));
        let g = compute(
            (1920, 1080),
            (1080, 1920),
            &comp(FrameLayout::Fill, 1.0, [0.0, 0.0]),
        );
        assert_eq!(g.draw_h, 1920);
        assert!(g.draw_w > 1080, "fill must overflow horizontally: {g:?}");
        assert!(g.x < 0 && g.visible.is_some());
    }

    #[test]
    fn contain_keeps_the_whole_frame_and_pads() {
        let g = compute(
            (1920, 1080),
            (1080, 1920),
            &comp(FrameLayout::Contain, 1.0, [0.0, 0.0]),
        );
        assert_eq!((g.draw_w, g.draw_h), (1080, 608));
        assert!(g.x == 0 && g.y > 0, "{g:?}");
        let top = compute(
            (1920, 1080),
            (1080, 1920),
            &comp(FrameLayout::Top, 1.0, [0.0, 0.0]),
        );
        assert!(top.y <= 1, "top alignment: {top:?}");
        let bottom = compute(
            (1920, 1080),
            (1080, 1920),
            &comp(FrameLayout::Bottom, 1.0, [0.0, 0.0]),
        );
        assert!(
            bottom.y + bottom.draw_h as i32 >= 1918,
            "bottom: {bottom:?}"
        );
    }

    #[test]
    fn offsets_move_and_all_four_sides_can_overflow() {
        let out = (1080, 1080);
        let src = (1920, 1080);
        let left = compute(src, out, &comp(FrameLayout::Free, 1.0, [-2.0, 0.0]));
        assert!(left.x < 0 && left.visible.is_none(), "off left: {left:?}");
        let right = compute(src, out, &comp(FrameLayout::Free, 1.0, [2.0, 0.0]));
        assert!(
            right.x > 1080 && right.visible.is_none(),
            "off right: {right:?}"
        );
        let up = compute(src, out, &comp(FrameLayout::Free, 1.0, [0.0, -2.0]));
        assert!(up.visible.is_none() && up.y < 0, "off top: {up:?}");
        let down = compute(src, out, &comp(FrameLayout::Free, 1.0, [0.0, 2.0]));
        assert!(
            down.visible.is_none() && down.y > 1080,
            "off bottom: {down:?}"
        );
    }

    #[test]
    fn partial_overflow_keeps_a_visible_slice() {
        let g = compute(
            (1920, 1080),
            (1080, 1080),
            &comp(FrameLayout::Free, 1.0, [-0.6, 0.0]),
        );
        let v = g.visible.expect("edge slice visible");
        assert!(v[0] == 0 && v[2] > 0 && v[2] < 1080, "{g:?}");
    }

    #[test]
    fn zoom_extremes_stay_finite_and_centred() {
        for z in [0.05_f32, 1.0, 5.0] {
            let g = compute(
                (1920, 1080),
                (1080, 1080),
                &comp(FrameLayout::Free, z, [0.0, 0.0]),
            );
            assert!(g.draw_w >= 2 && g.draw_h >= 2);
            assert!((g.x + g.draw_w as i32 / 2 - 540).abs() <= 1, "z={z}: {g:?}");
        }
        let small = compute(
            (1920, 1080),
            (1080, 1080),
            &comp(FrameLayout::Free, 0.05, [0.0, 0.0]),
        );
        let big = compute(
            (1920, 1080),
            (1080, 1080),
            &comp(FrameLayout::Free, 5.0, [0.0, 0.0]),
        );
        assert!(small.draw_w < big.draw_w);
    }

    #[test]
    fn geometry_follows_ratios_not_pixels() {
        let a = compute(
            (1920, 1080),
            (1920, 1080),
            &comp(FrameLayout::Contain, 1.0, [0.0, 0.0]),
        );
        let b = compute(
            (1920, 1080),
            (3840, 2160),
            &comp(FrameLayout::Contain, 1.0, [0.0, 0.0]),
        );
        let fa = a.draw_w as f64 / 1920.0;
        let fb = b.draw_w as f64 / 3840.0;
        assert!((fa - fb).abs() < 0.002, "{fa} vs {fb}");
    }

    #[test]
    fn graph_shape_per_background() {
        let src = (1920, 1080);
        let out = (1080, 1920);
        for bg in [
            Background::Blur { amount: 12. },
            Background::Solid { color: [1, 2, 3] },
            Background::Gradient {
                a: [1, 2, 3],
                b: [4, 5, 6],
            },
            Background::Image {
                path: "x.png".into(),
            },
            Background::Transparent,
        ] {
            let mut c = comp(FrameLayout::Fill, 1.0, [0.0, 0.0]);
            c.background = bg.clone();
            let graph = filter_complex(&c, src, out, 30);
            assert!(graph.contains("overlay=x="), "{bg:?}: {graph}");
            assert!(graph.ends_with("[out]"));
            assert!(graph.contains("shortest=1"));
            if bg.is_transparent() {
                assert!(graph.contains("yuva420p"), "{graph}");
            } else {
                assert!(
                    graph.contains("yuv420p") && !graph.contains("yuva420p"),
                    "{graph}"
                );
            }
        }
    }

    #[test]
    fn sanitize_rejects_nan_and_infinity() {
        let mut c = comp(FrameLayout::Free, f32::NAN, [f32::INFINITY, 0.0]);
        c.sanitize();
        assert!(c.is_finite());
        assert_eq!(c.zoom, 1.0);
        assert_eq!(c.offset[0], 0.0);
        let mut c2 = comp(FrameLayout::Free, 99.0, [-1e9, 1e9]);
        c2.sanitize();
        assert_eq!(c2.zoom, 5.0);
        assert_eq!(c2.offset, [-100.0, 100.0]);
    }

    #[test]
    fn alpha_only_for_webm_vp9() {
        assert!(alpha_supported(Container::Webm, Codec::Vp9));
        assert!(!alpha_supported(Container::Mp4, Codec::H264));
        assert!(!alpha_supported(Container::Mkv, Codec::H264));
    }

    #[test]
    fn background_inputs_match_kind() {
        let out = (640, 360);
        let mut blur = comp(FrameLayout::Fill, 1.0, [0.0, 0.0]);
        blur.background = Background::Blur { amount: 12. };
        assert!(background_inputs(&blur, out, 30).is_empty());
        let mut clear = comp(FrameLayout::Fill, 1.0, [0.0, 0.0]);
        clear.background = Background::Transparent;
        assert!(background_inputs(&clear, out, 30).is_empty());
        let mut c = comp(FrameLayout::Fill, 1.0, [0.0, 0.0]);
        c.background = Background::Image {
            path: "bg.png".into(),
        };
        let args = background_inputs(&c, out, 30);
        assert_eq!(args.len(), 1);
        assert!(args[0].iter().any(|a| a == "bg.png"));
    }
}

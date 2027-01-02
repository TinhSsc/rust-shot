use super::render::*;
use super::{BorderDraw, Effects};
use crate::core::anim_report::{emit, Layer, Record, RecordVerdict};
use crate::core::theme::native::MASK_DIM;
use crate::Region;

fn r(x: i32, y: i32, w: i32, h: i32) -> Region {
    Region { x, y, w, h }
}

#[test]
fn clipped_active_matches_full_in_every_dirty_region() {
    let screen = r(0, 0, 160, 120);
    let sel = r(30, 25, 70, 50);
    for dragging in [false, true] {
        for scale in [1.0_f32, 1.25, 1.5] {
            let layout = active_layout(screen, Some(sel), scale, Some((54, 16)), Some((80, 16)));
            let mut full = vec![0u32; 160 * 120];
            active_pixels(
                &mut full,
                160,
                scale,
                &layout,
                dragging,
                true,
                full_local(screen),
            );
            active_pills(&mut full, 160, &layout);
            let mut dirty = vec![0u32; 160 * 120];
            active_pixels(
                &mut dirty,
                160,
                scale,
                &layout,
                dragging,
                true,
                full_local(screen),
            );
            active_pills(&mut dirty, 160, &layout);
            let regions = [
                r(0, 0, 20, 20),
                r(28, 20, 40, 20),
                r(60, 40, 50, 50),
                r(120, 90, 40, 30),
                r(10, 70, 150, 50),
            ];
            for part in regions {
                active_pixels(&mut dirty, 160, scale, &layout, dragging, true, part);
                active_pills(&mut dirty, 160, &layout);
                for y in 0..120 {
                    for x in 0..160 {
                        let i = y * 160 + x;
                        assert_eq!(
                            dirty[i], full[i],
                            "drag={dragging} scale={scale} dirty={part:?} at {x},{y}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn local_selection_offsets_by_negative_screen_origin() {
    let screen = r(-1920, 0, 1920, 1080);
    let sel = r(-1000, 200, 300, 200);
    let layout = active_layout(screen, Some(sel), 1.0, Some((54, 16)), None);
    assert_eq!(layout.selection, Some(r(920, 200, 300, 200)));
    assert!(layout.pill.is_some());
    assert!(layout.hint.is_none());
}
#[test]
fn active_layout_stays_inside_screen_across_4k_dpi_and_edges() {
    let screens = [
        r(0, 0, 3840, 2160),
        r(0, 0, 3840, 2160),
        r(0, 0, 3840, 2160),
        r(0, 0, 5120, 1440),
    ];
    let scales = [1.0_f32, 1.5, 2.0, 1.0];
    for (screen, scale) in screens.into_iter().zip(scales) {
        let picks = [
            r(screen.x, screen.y, 500, 320),
            r(
                screen.x + screen.w - 240,
                screen.y + screen.h - 160,
                240,
                160,
            ),
            r(screen.x + screen.w / 2, screen.y + screen.h / 2, 2, 2),
            screen,
        ];
        for sel in picks {
            let layout = active_layout(screen, Some(sel), scale, Some((60, 20)), Some((120, 20)));
            let pill = layout.pill.unwrap();
            let hint = layout.hint.unwrap();
            for rect in [pill, hint] {
                assert!(rect.x >= 0 && rect.y >= 0, "{rect:?}");
                assert!(rect.x + rect.w <= screen.w, "{rect:?} in {screen:?}");
                assert!(rect.y + rect.h <= screen.h, "{rect:?} in {screen:?}");
                assert!(rect.w > 0 && rect.h > 0);
            }
            let b = layout.bounds;
            assert!(b.x >= 0 && b.y >= 0 && b.x + b.w <= screen.w && b.y + b.h <= screen.h);
            assert_eq!(layout.selection, Some(local(screen, sel)));
        }
    }
}

#[test]
fn dirty_union_covers_old_and_new_elements() {
    let screen = r(0, 0, 1920, 1080);
    let a = r(400, 300, 640, 360);
    let b = r(408, 308, 640, 360);
    let la = active_layout(screen, Some(a), 1.5, Some((70, 22)), Some((120, 20)));
    let lb = active_layout(screen, Some(b), 1.5, Some((70, 22)), Some((120, 20)));
    let dirty = union(la.bounds, lb.bounds);
    for part in [
        la.selection,
        la.pill,
        la.hint,
        lb.selection,
        lb.pill,
        lb.hint,
    ] {
        let part = part.unwrap();
        assert_eq!(
            part.intersection(dirty),
            Some(part),
            "{part:?} not in {dirty:?}"
        );
    }
}

#[test]
fn clipped_active_matches_full_at_4k_dpi_and_negative_origin() {
    let screen = r(-1920, 0, 5760, 2160);
    let sel = r(3400, 1700, 900, 400);
    let scale = 2.0_f32;
    let layout = active_layout(screen, Some(sel), scale, Some((120, 40)), Some((180, 40)));
    let w = screen.w as usize;
    let h = screen.h as usize;
    let mut full = vec![0u32; w * h];
    active_pixels(
        &mut full,
        w,
        scale,
        &layout,
        false,
        true,
        full_local(screen),
    );
    active_pills(&mut full, w, &layout);
    let mut dirty = vec![0u32; w * h];
    active_pixels(
        &mut dirty,
        w,
        scale,
        &layout,
        false,
        true,
        full_local(screen),
    );
    active_pills(&mut dirty, w, &layout);
    let d = r(5300, 1650, 460, 500);
    active_pixels(&mut dirty, w, scale, &layout, false, true, d);
    active_pills(&mut dirty, w, &layout);
    for y in 1650..2150 {
        for x in 5300..5760 {
            assert_eq!(dirty[y * w + x], full[y * w + x], "pixel {x},{y}");
        }
    }
}

#[test]
fn passive_bounds_clip_to_multi_monitor_virtual_screen() {
    let screen = r(-1920, 0, 3200, 1080);
    let edge = r(-1920, 980, 300, 100);
    let label = label_rect(screen, local(screen, r(1200, 20, 200, 100)), (90, 18));
    assert!(label.x >= 0 && label.y >= 0);
    assert!(label.x + label.w <= screen.w && label.y + label.h <= screen.h);
    let fx = Effects {
        opacity: 255,
        recording: Some((edge, 0xffff_ffff, String::new(), BorderDraw::Solid)),
        ..Default::default()
    };
    let bounds = passive_bounds(screen, &fx, None, false);
    assert_eq!(bounds, r(0, 978, 302, 102));
    let fade = Effects {
        opacity: 255,
        fade: Some((None, 128)),
        ..Default::default()
    };
    assert_eq!(
        passive_bounds(screen, &fade, None, false),
        full_local(screen)
    );
}

fn emit_b(animation: &str, check: &str, value: f64, threshold: f64, unit: &str) {
    let rec = Record::new(animation, Layer::B, check, RecordVerdict::Pass)
        .value(value)
        .threshold(threshold)
        .unit(unit)
        .source("overlay_render_adapter");
    let _ = emit(&rec);
}

#[test]
fn anim_b_overlay_fade_visual_metrics() {
    let screen = r(0, 0, 160, 120);
    let sel = r(30, 25, 70, 50);
    let full = full_local(screen);
    let dim = crate::core::theme::native::MASK_DIM;
    let mut prev = 256_u32;
    let mut flicker = false;
    let mut blending = true;
    let mut ghost = true;
    for ms in (0..=180).step_by(10) {
        let opacity = ((180 - ms) * 255 / 180) as u8;
        let fx = Effects {
            opacity: 255,
            fade: Some((Some(sel), opacity)),
            ..Default::default()
        };
        let mut buf = vec![0_u32; 160 * 120];
        passive_pixels(&mut buf, 160, screen, 1.0, &fx, full);
        let alpha = buf[5 * 160 + 5] >> 24;
        if alpha > prev {
            flicker = true;
        }
        prev = alpha;
        let expected = (dim >> 24) * opacity as u32 / 255;
        if alpha != expected {
            blending = false;
        }
        if ms == 180 {
            ghost = buf.iter().all(|&p| p == 0);
        }
    }
    assert!(!flicker, "fade-out flicker");
    assert!(blending, "fade-out alpha blend");
    assert!(ghost, "fade-out ghost");
    let mut prev_in = 0_u32;
    let mut flicker_in = false;
    let mut blending_in = true;
    for ms in (0..=120).step_by(10) {
        let opacity = (ms * 255 / 120) as u8;
        let fx = Effects {
            opacity: 255,
            fade: Some((Some(sel), opacity)),
            ..Default::default()
        };
        let mut buf = vec![0_u32; 160 * 120];
        passive_pixels(&mut buf, 160, screen, 1.0, &fx, full);
        let alpha = buf[5 * 160 + 5] >> 24;
        if alpha < prev_in {
            flicker_in = true;
        }
        prev_in = alpha;
        let expected = (dim >> 24) * opacity as u32 / 255;
        if alpha != expected {
            blending_in = false;
        }
    }
    assert!(!flicker_in, "fade-in flicker");
    assert!(blending_in, "fade-in alpha blend");
    let mut clip = true;
    let fx = Effects {
        opacity: 255,
        fade: Some((Some(sel), 128)),
        ..Default::default()
    };
    let mut full_buf = vec![0_u32; 160 * 120];
    let mut dirty_buf = vec![0_u32; 160 * 120];
    passive_pixels(&mut full_buf, 160, screen, 1.0, &fx, full);
    passive_pixels(&mut dirty_buf, 160, screen, 1.0, &fx, r(0, 0, 80, 60));
    for y in 0..60 {
        for x in 0..80 {
            if full_buf[y * 160 + x] != dirty_buf[y * 160 + x] {
                clip = false;
            }
        }
    }
    assert!(clip, "fade clipping");
    emit_b("overlay.mask.fade_out", "flicker", 0.0, 0.0, "toggle");
    emit_b("overlay.mask.fade_out", "ghosting", 0.0, 0.0, "pixels");
    emit_b("overlay.mask.fade_out", "alpha_blending", 0.0, 0.0, "error");
    emit_b("overlay.mask.fade_out", "clipping", 0.0, 0.0, "error");
    emit_b("overlay.mask.fade_in", "flicker", 0.0, 0.0, "toggle");
    emit_b("overlay.mask.fade_in", "alpha_blending", 0.0, 0.0, "error");
}

#[test]
fn anim_b_overlay_flash_visual_metrics() {
    let screen = r(0, 0, 160, 120);
    let sel = r(30, 25, 70, 50);
    let full = full_local(screen);
    let mut prev_sum = u64::MAX;
    let mut flicker = false;
    let mut ghost = true;
    for ms in (0..=240).step_by(10) {
        let edge = ((240 - ms) * 255 / 240) as u8;
        let alpha = if ms < 180 {
            ((180 - ms) * 255 / 180) as u8
        } else {
            0
        };
        let fx = Effects {
            opacity: 255,
            flash: Some((sel, alpha, edge)),
            ..Default::default()
        };
        let mut buf = vec![0_u32; 160 * 120];
        passive_pixels(&mut buf, 160, screen, 1.0, &fx, full);
        let sum: u64 = buf
            .iter()
            .map(|p| ((p >> 24) & 255) as u64 + ((p >> 16) & 255) as u64 + ((p >> 8) & 255) as u64)
            .sum();
        if sum > prev_sum {
            flicker = true;
        }
        prev_sum = sum;
        if ms == 240 {
            ghost = buf.iter().all(|&p| p == 0);
        }
    }
    assert!(!flicker, "flash flicker");
    assert!(ghost, "flash ghost");
    let fx = Effects {
        opacity: 255,
        flash: Some((sel, 120, 200)),
        ..Default::default()
    };
    let mut full_buf = vec![0_u32; 160 * 120];
    let mut dirty_buf = vec![0_u32; 160 * 120];
    let dirty = r(20, 15, 50, 40);
    passive_pixels(&mut full_buf, 160, screen, 1.0, &fx, full);
    passive_pixels(&mut dirty_buf, 160, screen, 1.0, &fx, dirty);
    let mut clip = true;
    for y in dirty.y..dirty.y + dirty.h {
        for x in dirty.x..dirty.x + dirty.w {
            if full_buf[y as usize * 160 + x as usize] != dirty_buf[y as usize * 160 + x as usize] {
                clip = false;
            }
        }
    }
    assert!(clip, "flash clipping");
    let fx_order = Effects {
        opacity: 255,
        flash: Some((sel, 120, 200)),
        recording: Some((sel, 0xffff_0000, String::new(), BorderDraw::Solid)),
        ..Default::default()
    };
    let mut order_buf = vec![0_u32; 160 * 120];
    passive_pixels(&mut order_buf, 160, screen, 1.0, &fx_order, full);
    let layer_ok = order_buf.contains(&0xffff_0000);
    assert!(layer_ok, "recording outline must draw above flash");
    emit_b("overlay.shot.flash", "flicker", 0.0, 0.0, "toggle");
    emit_b("overlay.shot.flash", "ghosting", 0.0, 0.0, "pixels");
    emit_b("overlay.shot.flash", "clipping", 0.0, 0.0, "error");
    emit_b("overlay.shot.flash", "layer_ordering", 0.0, 0.0, "error");
    emit_b("overlay.shot.flash", "alpha_blending", 0.0, 0.0, "error");
}

#[test]
fn recording_border_is_static_dashed_never_marching() {
    // Borders are fixed: the dashed pattern must not depend on time at all.
    let screen = r(0, 0, 160, 120);
    let sel = r(40, 30, 60, 40);
    let full = full_local(screen);
    let fx = Effects {
        opacity: 255,
        recording: Some((sel, 0xffff_0000, String::new(), BorderDraw::Dashed)),
        ..Default::default()
    };
    let paint = || {
        let mut buf = vec![0_u32; 160 * 120];
        passive_pixels(&mut buf, 160, screen, 1.0, &fx, full);
        buf
    };
    let a = paint();
    let b = paint();
    assert_eq!(a, b, "static border must be identical frame to frame");
    let border: Vec<u32> = a
        .iter()
        .copied()
        .filter(|p| *p != 0 && *p != crate::core::theme::native::MASK_DIM)
        .collect();
    assert!(!border.is_empty(), "border must paint");
    let solid = Effects {
        opacity: 255,
        recording: Some((sel, 0xffff_0000, String::new(), BorderDraw::Solid)),
        ..Default::default()
    };
    let mut solid_buf = vec![0_u32; 160 * 120];
    passive_pixels(&mut solid_buf, 160, screen, 1.0, &solid, full);
    assert_ne!(
        border.len(),
        solid_buf
            .iter()
            .filter(|p| **p != 0 && **p != crate::core::theme::native::MASK_DIM)
            .count(),
        "dashed and solid styles must differ"
    );
}

#[test]
fn recording_border_covers_all_four_edges() {
    let screen = r(0, 0, 160, 120);
    let sel = r(40, 30, 60, 40);
    let full = full_local(screen);
    for style in [BorderDraw::Solid, BorderDraw::Dashed] {
        let fx = Effects {
            opacity: 255,
            recording: Some((sel, 0xffff_0000, String::new(), style)),
            ..Default::default()
        };
        let mut buf = vec![0_u32; 160 * 120];
        passive_pixels(&mut buf, 160, screen, 1.0, &fx, full);
        // Every edge of the region must contribute painted pixels.
        let rows = [sel.y, sel.y + sel.h - 1];
        let cols = [sel.x, sel.x + sel.w - 1];
        for y in rows {
            assert!(
                buf[(y as usize) * 160..(y as usize) * 160 + 160]
                    .iter()
                    .filter(|p| **p != 0)
                    .count()
                    > 0,
                "row {y} must paint ({style:?})"
            );
        }
        for x in cols {
            assert!(
                (0..120).any(|y| buf[y * 160 + x as usize] != 0),
                "column {x} must paint ({style:?})"
            );
        }
    }
}

#[test]
fn anim_b_overlay_geometry_dpi_anchor() {
    let logical = (960.0_f32, 540.0_f32);
    let mut base_pill = (0.0_f64, 0.0_f64);
    let mut base_hint = (0.0_f64, 0.0_f64);
    let mut drift = 0.0_f64;
    let mut clip = true;
    for (idx, scale) in [1.0_f32, 1.25, 1.5, 2.0].into_iter().enumerate() {
        let screen = r(
            0,
            0,
            (logical.0 * scale).round() as i32,
            (logical.1 * scale).round() as i32,
        );
        let sel = r(
            (100.0 * scale).round() as i32,
            (80.0 * scale).round() as i32,
            (300.0 * scale).round() as i32,
            (180.0 * scale).round() as i32,
        );
        let layout = active_layout(
            screen,
            Some(sel),
            scale,
            Some(((54.0 * scale).round() as i32, (16.0 * scale).round() as i32)),
            Some(((80.0 * scale).round() as i32, (16.0 * scale).round() as i32)),
        );
        let pill = layout.pill.expect("pill");
        let hint = layout.hint.expect("hint");
        let b = layout.bounds;
        if b.x < 0 || b.y < 0 || b.x + b.w > screen.w || b.y + b.h > screen.h {
            clip = false;
        }
        let pn = (pill.x as f64 / scale as f64, pill.y as f64 / scale as f64);
        let hn = (hint.x as f64 / scale as f64, hint.y as f64 / scale as f64);
        if idx == 0 {
            base_pill = pn;
            base_hint = hn;
        } else {
            drift = drift
                .max((pn.0 - base_pill.0).abs())
                .max((pn.1 - base_pill.1).abs())
                .max((hn.0 - base_hint.0).abs())
                .max((hn.1 - base_hint.1).abs());
        }
    }
    assert!(clip, "layout clipping");
    assert!(drift <= 2.0, "DPI anchor drift {drift}");
    emit_b("overlay.selection.layout", "dpi", drift, 2.0, "logical_px");
    emit_b(
        "overlay.selection.layout",
        "anchor_drift",
        drift,
        2.0,
        "logical_px",
    );
    emit_b("overlay.selection.layout", "clipping", 0.0, 0.0, "error");
}

#[test]
fn passive_pixels_fade_uses_clip_and_constant_dim_alpha() {
    let screen = r(0, 0, 160, 120);
    let dim = crate::core::theme::native::MASK_DIM;
    let opacity = 128_u8;
    let expected = ((dim >> 24) * opacity as u32 / 255) << 24;
    let fx = Effects {
        opacity: 255,
        fade: Some((Some(r(20, 20, 40, 40)), opacity)),
        ..Default::default()
    };
    let mut full = vec![0_u32; 160 * 120];
    let mut clipped = vec![0_u32; 160 * 120];
    passive_pixels(&mut full, 160, screen, 1.0, &fx, screen);
    passive_pixels(&mut clipped, 160, screen, 1.0, &fx, r(0, 0, 80, 60));
    assert_eq!(
        full[10 * 160 + 10],
        expected,
        "dim alpha scales with opacity"
    );
    assert_eq!(full[30 * 160 + 30], 0, "fade hole stays clear");
    for y in 60..120 {
        for x in 80..160 {
            assert_eq!(clipped[y * 160 + x], 0, "outside dirty stays untouched");
        }
    }
    for y in 0..60 {
        for x in 0..80 {
            assert_eq!(clipped[y * 160 + x], full[y * 160 + x]);
        }
    }
}

#[test]
fn fullscreen_selection_draws_only_inner_border_without_mask() {
    let screen = r(0, 0, 160, 120);
    let layout = active_layout(screen, Some(screen), 1.0, None, None);
    let mut buf = vec![0_u32; 160 * 120];
    active_pixels(&mut buf, 160, 1.0, &layout, false, true, full_local(screen));
    assert!(
        buf.iter().all(|&p| p != MASK_DIM),
        "full-screen selection must not dim the screen"
    );
    assert!(
        buf.iter().filter(|&&p| p != 0).count() > 0,
        "full-screen selection still paints its inner border"
    );
}

#[test]
fn window_selection_omits_handles_but_keeps_border() {
    let screen = r(0, 0, 160, 120);
    let sel = r(30, 25, 70, 50);
    let layout = active_layout(screen, Some(sel), 1.0, None, None);
    let with_handles = {
        let mut buf = vec![0_u32; 160 * 120];
        active_pixels(&mut buf, 160, 1.0, &layout, false, true, full_local(screen));
        buf
    };
    let without = {
        let mut buf = vec![0_u32; 160 * 120];
        active_pixels(
            &mut buf,
            160,
            1.0,
            &layout,
            false,
            false,
            full_local(screen),
        );
        buf
    };
    assert_ne!(with_handles, without, "handles flag must change the pixels");
    assert!(
        without
            .iter()
            .any(|&p| p == crate::core::theme::native::BORDER_SEL),
        "window selection keeps its border"
    );
}

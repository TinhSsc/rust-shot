use super::effects::publish_layered;
use super::render;
use super::*;
use crate::core::anim_report::{emit, BenchScope, Layer, Record, RecordVerdict};
use crate::platform::bitmap::Bitmap;
use std::ptr::null_mut;
use std::time::Instant;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

fn make_window(x: i32, y: i32, w: i32, h: i32) -> HWND {
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            windows_sys::core::w!("STATIC"),
            std::ptr::null(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            null_mut(),
            std::ptr::null(),
        );
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        hwnd
    }
}

fn render_frame(
    bitmap: &mut Bitmap,
    w: i32,
    scale: f32,
    layout: &render::ActiveLayout,
    dirty: Region,
    dragging: bool,
) {
    let pixels = bitmap.pixels();
    render::active_pixels(pixels, w as usize, scale, layout, dragging, true, dirty);
    render::active_pills(pixels, w as usize, layout);
}

fn bench_pixels() {
    let sizes = [
        (1536, 864, 1.0_f32),
        (1920, 1080, 1.0),
        (3840, 2160, 1.5),
        (5120, 1440, 1.0),
    ];
    for (w, h, scale) in sizes {
        let screen = Region { x: 0, y: 0, w, h };
        let full = Region { x: 0, y: 0, w, h };
        let selection = Region {
            x: w / 4,
            y: h / 4,
            w: w / 3,
            h: h / 3,
        };
        let layout = render::active_layout(screen, Some(selection), scale, Some((54, 16)), None);
        let shifted = Region {
            x: selection.x + 8,
            y: selection.y + 8,
            ..selection
        };
        let layout2 = render::active_layout(screen, Some(shifted), scale, Some((54, 16)), None);
        let dirty = render::union(layout.bounds, layout2.bounds);
        let mut bitmap = Bitmap::new(w, h).unwrap();
        let mut full_times = Vec::new();
        for _ in 0..25 {
            let start = Instant::now();
            render_frame(&mut bitmap, w, scale, &layout, full, false);
            full_times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let mut dirty_times = Vec::new();
        for i in 0..25 {
            let start = Instant::now();
            let l = if i % 2 == 0 { &layout2 } else { &layout };
            render_frame(&mut bitmap, w, scale, l, dirty, false);
            dirty_times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let mut drag_times = Vec::new();
        for i in 0..25 {
            let start = Instant::now();
            let l = if i % 2 == 0 { &layout2 } else { &layout };
            render_frame(&mut bitmap, w, scale, l, dirty, true);
            drag_times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        println!(
            "PIXELS {w}x{h}@{scale} full_ms={:.3} dirty_ms={:.3} drag_dirty_ms={:.3} dirty_area={:.1}%",
            median(full_times),
            median(dirty_times),
            median(drag_times),
            100.0 * (dirty.w as f64 * dirty.h as f64) / (w as f64 * h as f64)
        );
    }
}

fn bench_bitmap_create() {
    for (w, h) in [(1536, 864), (1920, 1080), (3840, 2160), (5120, 1440)] {
        let mut times = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            let b = Bitmap::new(w, h).unwrap();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            drop(b);
        }
        println!("BITMAP_CREATE {w}x{h} median_ms={:.3}", median(times));
    }
}

fn bench_publish() {
    let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        let x = vx + vw + 64;
        let y = vy + 64;
        let hwnd = make_window(x, y, w, h);
        if hwnd.is_null() {
            println!("PUBLISH {w}x{h} skipped");
            continue;
        }
        let mut bitmap = Bitmap::new(w, h).unwrap();
        let screen = Region { x, y, w, h };
        let selection = Region {
            x: w / 4,
            y: h / 4,
            w: w / 3,
            h: h / 3,
        };
        let layout = render::active_layout(screen, Some(selection), 1.0, Some((54, 16)), None);
        render_frame(&mut bitmap, w, 1.0, &layout, screen, false);
        let ok = publish_layered(hwnd, screen, bitmap.dc, 255, None);
        let mut full = Vec::new();
        let mut dirty = Vec::new();
        for i in 0..15 {
            render_frame(&mut bitmap, w, 1.0, &layout, screen, false);
            let start = Instant::now();
            let _ = publish_layered(hwnd, screen, bitmap.dc, (230 + i * 3) as u8, None);
            full.push(start.elapsed().as_secs_f64() * 1000.0);
            let d = Region {
                x: selection.x,
                y: selection.y,
                w: selection.w + 160,
                h: selection.h + 80,
            };
            let start = Instant::now();
            let _ = publish_layered(hwnd, screen, bitmap.dc, 255, Some(d));
            dirty.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
            DestroyWindow(hwnd);
        }
        println!(
            "PUBLISH {w}x{h} ok={ok} full_ms={:.3} dirty_ms={:.3}",
            median(full),
            median(dirty)
        );
    }
}

fn bench_misc() {
    let mut access = Vec::new();
    for _ in 0..200 {
        let start = Instant::now();
        let _ = crate::platform::accessibility::animations_enabled();
        access.push(start.elapsed().as_secs_f64() * 1e6);
    }
    println!("ACCESSIBILITY_READ median_us={:.2}", median(access));
    let mut wins = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let list = super::windows();
        wins.push(start.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(list.len());
    }
    println!("WINDOW_SCAN median_ms={:.3}", median(wins));
}

#[test]
#[ignore = "native layered window; requires explicit -AllowNative"]
fn perf_baseline_and_after() {
    bench_pixels();
    bench_bitmap_create();
    bench_publish();
    bench_misc();
}

#[test]
fn anim_c_component_benchmark_closure_only() {
    let screen = Region {
        x: 0,
        y: 0,
        w: 640,
        h: 360,
    };
    let sel = Region {
        x: 160,
        y: 90,
        w: 200,
        h: 120,
    };
    let layout = render::active_layout(screen, Some(sel), 1.0, Some((54, 16)), Some((80, 16)));
    let mut buf = vec![0_u32; 640 * 360];
    for _ in 0..3 {
        render::active_pixels(&mut buf, 640, 1.0, &layout, false, true, screen);
        render::active_pills(&mut buf, 640, &layout);
    }
    let fx = Effects {
        opacity: 255,
        flash: Some((sel, 120, 200)),
        ..Default::default()
    };
    let mut times = Vec::new();
    for i in 0..15 {
        let start = Instant::now();
        render::active_pixels(&mut buf, 640, 1.0, &layout, i % 2 == 1, true, screen);
        render::active_pills(&mut buf, 640, &layout);
        render::passive_pixels(&mut buf, 640, screen, 1.0, &fx, screen);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let med = median(times);
    assert!(
        med.is_finite() && med > 0.0,
        "component closure median {med}"
    );
    let rec = Record::new(
        "overlay.render.component",
        Layer::C,
        "component_render_ms",
        RecordVerdict::Pass,
    )
    .value(med)
    .unit("ms")
    .source("closure_time")
    .bench_scope(BenchScope::Component);
    let _ = emit(&rec);
}

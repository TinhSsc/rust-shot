use crate::features::capture;
use crate::features::recording::manifest::Manifest;
use crate::platform::bitmap::Bitmap;
use crate::settings::preferences::Preferences;
use crate::ui::toolbar::{self, Panel, State};
use eframe::egui::{self, Context, RawInput, Rect};
use image::RgbaImage;
use std::ffi::c_void;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows_sys::Win32::Graphics::Gdi::{BitBlt, SRCCOPY};

#[link(name = "user32")]
extern "system" {
    fn GetGuiResources(hprocess: *mut c_void, flags: u32) -> u32;
}
#[link(name = "psapi")]
extern "system" {
    fn GetProcessMemoryInfo(
        hprocess: *mut c_void,
        counters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCounters {
    cb: u32,
    page_faults: u32,
    peak_working_set: usize,
    working_set: usize,
    quota_peak_paged: usize,
    quota_paged: usize,
    quota_peak_non_paged: usize,
    quota_non_paged: usize,
    pagefile: usize,
    peak_pagefile: usize,
}
fn gdi_count() -> u32 {
    let handle = unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() };
    unsafe { GetGuiResources(handle, 0) }
}
fn private_bytes() -> usize {
    let mut c = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };
    let handle = unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() };
    unsafe {
        GetProcessMemoryInfo(handle, &mut c, c.cb);
    }
    c.pagefile
}
pub(super) fn stats(mut v: Vec<f64>) -> (f64, f64, f64, f64) {
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    let at = |p: f64| {
        v[((n as f64 * p).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1)]
    };
    (at(0.5), at(0.95), at(0.99), *v.last().unwrap())
}
fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-perf-{tag}-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
fn pattern_image(w: u32, h: u32) -> RgbaImage {
    let count = w as usize * h as usize;
    let mut data = vec![0u8; count * 4];
    for i in 0..count {
        let x = i as u32 % w;
        let y = i as u32 / w;
        let p = &mut data[i * 4..i * 4 + 4];
        p[0] = (x.wrapping_mul(13) ^ y.wrapping_mul(7)) as u8;
        p[1] = (x.wrapping_add(y.wrapping_mul(3))) as u8;
        p[2] = ((x / 3) ^ (y / 5)) as u8;
        p[3] = 255;
    }
    RgbaImage::from_raw(w, h, data).unwrap()
}
pub(super) fn frame_once(
    ctx: &Context,
    state: &mut State,
    time: f64,
    size: (f32, f32),
) -> (f64, usize, Duration) {
    let start = Instant::now();
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::pos2(0., 0.),
                egui::vec2(size.0, size.1),
            )),
            time: Some(time),
            predicted_dt: 1. / 60.,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = state.dimensions(ctx, size.0);
            let nav = Rect::from_min_size(egui::pos2(0., 0.), egui::vec2(w, toolbar::HEIGHT));
            let panel = (h > 0.).then(|| {
                Rect::from_min_size(egui::pos2(0., 60.), egui::vec2(state.panel_width(), h))
            });
            let _ = toolbar::render(state, ctx, nav, panel);
        },
    );
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    let shapes = out.shapes.len();
    let wait = out
        .viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .unwrap_or(Duration::MAX);
    (elapsed, shapes, wait)
}
fn bench_state(name: &str, state: &mut State, frames: usize) {
    let ctx = Context::default();
    toolbar::setup(&ctx);
    let mut time = 0.0;
    for _ in 0..30 {
        let _ = frame_once(&ctx, state, time, (850., 480.));
        time += 1. / 60.;
    }
    let mut times = Vec::with_capacity(frames);
    let mut shapes = 0usize;
    let mut wait = Duration::MAX;
    for _ in 0..frames {
        let (ms, s, w) = frame_once(&ctx, state, time, (850., 480.));
        times.push(ms);
        shapes = shapes.max(s);
        wait = wait.min(w);
        time += 1. / 60.;
    }
    let (p50, p95, p99, max) = stats(times);
    let wait_ms = if wait == Duration::MAX {
        -1i64
    } else {
        wait.as_millis() as i64
    };
    println!(
        "PERF frame {name} scope=component samples={frames} p50_ms={p50:.3} p95_ms={p95:.3} p99_ms={p99:.3} max_ms={max:.3} shapes={shapes} egui_wait_ms={wait_ms}"
    );
}
fn bench_startup() {
    let dir = temp_dir("startup");
    let _env = crate::core::export::env_lock();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let prefs = Preferences::default();
    prefs.save().unwrap();
    let mut load = Vec::new();
    for _ in 0..60 {
        let start = Instant::now();
        let p = Preferences::load();
        load.push(start.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(p);
    }
    std::fs::write(dir.join("history.json"), b"[]").unwrap();
    std::fs::write(dir.join("sessions.json"), b"[]").unwrap();
    for i in 0..4 {
        let session = format!("sess-{i}");
        let dir_s = crate::features::recording::manifest::session_dir(&session);
        std::fs::create_dir_all(&dir_s).unwrap();
        std::fs::write(dir_s.join("manifest.json"), b"{}").unwrap();
    }
    let mut disk = Vec::new();
    for _ in 0..30 {
        let start = Instant::now();
        let _ = std::fs::read(dir.join("history.json"));
        let _ = std::fs::read(dir.join("sessions.json"));
        let _ = Manifest::pending_scan();
        disk.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let mut idle = Vec::new();
    for _ in 0..1000 {
        let start = Instant::now();
        let s = State::idle(prefs.clone());
        idle.push(start.elapsed().as_secs_f64() * 1e6);
        std::hint::black_box(s);
    }
    let setup_start = Instant::now();
    let ctx = Context::default();
    toolbar::setup(&ctx);
    let mut st = State::idle(prefs.clone());
    let _ = frame_once(&ctx, &mut st, 0., (850., 480.));
    let first_frame = setup_start.elapsed().as_secs_f64() * 1000.0;
    let mut spawn_times = Vec::new();
    for _ in 0..50 {
        let start = Instant::now();
        std::thread::spawn(|| {}).join().unwrap();
        spawn_times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let (prefs_samples, disk_samples, spawn_samples, idle_samples) =
        (load.len(), disk.len(), spawn_times.len(), idle.len());
    let (a, a95, a99, amax) = stats(load);
    let (d, d95, d99, dmax) = stats(disk);
    let (e, _, _, _) = stats(idle);
    let (sp, sp95, sp99, spmax) = stats(spawn_times);
    println!(
        "PERF startup prefs_load scope=component samples={prefs_samples} p50_ms={a:.3} p95_ms={a95:.3} p99_ms={a99:.3} max_ms={amax:.3}"
    );
    println!(
        "PERF startup deferred_disk scope=component background=true samples={disk_samples} p50_ms={d:.3} p95_ms={d95:.3} p99_ms={d99:.3} max_ms={dmax:.3}"
    );
    println!(
        "PERF startup background_spawn scope=component samples={spawn_samples} p50_ms={sp:.3} p95_ms={sp95:.3} p99_ms={sp99:.3} max_ms={spmax:.3}"
    );
    println!(
        "PERF startup critical_path_synthetic scope=synthetic samples={prefs_samples} first_frame_samples=1 p50_ms={:.3} p95_ms={:.3} p99_ms={:.3} max_ms={:.3}",
        a + first_frame,
        a95 + first_frame,
        a99 + first_frame,
        amax + first_frame
    );
    println!(
        "PERF startup legacy_with_disk scope=synthetic samples={disk_samples} prefs_samples={prefs_samples} first_frame_samples=1 p50_ms={:.3} p95_ms={:.3} p99_ms={:.3} max_ms={:.3}",
        a + d + first_frame,
        a95 + d95 + first_frame,
        a99 + d99 + first_frame,
        amax + dmax + first_frame
    );
    println!("PERF startup idle_state scope=component samples={idle_samples} p50_us={e:.3}");
    println!(
        "PERF startup toolbar_setup_first_frame scope=component samples=1 first_frame_ms={first_frame:.3}"
    );
    drop(_cfg);
    drop(_env);
    let _ = std::fs::remove_dir_all(&dir);
}
fn legacy_rgba(pixels: &mut [u32], w: u32, h: u32) -> RgbaImage {
    let bytes =
        unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast::<u8>(), pixels.len() * 4) };
    let mut bytes = bytes.to_vec();
    for p in bytes.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    RgbaImage::from_raw(w, h, bytes).unwrap()
}
fn bench_capture() {
    for (w, h, iters) in [(1920i32, 1080i32, 20usize), (3840, 2160, 10)] {
        let mut src = Bitmap::new(w, h).unwrap();
        src.pixels().fill(0xff336699);
        let mut dst = Bitmap::new(w, h).unwrap();
        let mut copy = Vec::new();
        let mut convert = Vec::new();
        let mut legacy = Vec::new();
        for _ in 0..iters {
            let start = Instant::now();
            let ok = unsafe { BitBlt(dst.dc, 0, 0, w, h, src.dc, 0, 0, SRCCOPY) };
            assert!(ok != 0);
            copy.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            let img = legacy_rgba(dst.pixels(), w as u32, h as u32);
            std::hint::black_box(&img);
            legacy.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            let img = capture::rgba_from_pixels(dst.pixels(), w as u32, h as u32);
            std::hint::black_box(&img);
            convert.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let (c50, c95, c99, cmax) = stats(copy);
        let (v50, v95, v99, vmax) = stats(convert);
        let (l50, l95, l99, lmax) = stats(legacy);
        println!(
            "PERF capture {w}x{h} scope=component samples={iters} bitblt_p50_ms={c50:.3} bitblt_p95_ms={c95:.3} bitblt_p99_ms={c99:.3} bitblt_max_ms={cmax:.3} legacy_convert_p50_ms={l50:.3} legacy_convert_p95_ms={l95:.3} legacy_convert_p99_ms={l99:.3} legacy_convert_max_ms={lmax:.3} convert_p50_ms={v50:.3} convert_p95_ms={v95:.3} convert_p99_ms={v99:.3} convert_max_ms={vmax:.3}"
        );
    }
    bench_save_images();
}
fn bench_save_images() {
    let dir = temp_dir("save");
    for (w, h, iters) in [(1920u32, 1080u32, 5usize), (3840, 2160, 3)] {
        let img = pattern_image(w, h);
        for ext in ["png", "jpg", "webp"] {
            let mut times = Vec::with_capacity(iters);
            for i in 0..iters {
                let path = dir.join(format!("shot-{w}x{h}-{i}.{ext}"));
                let start = Instant::now();
                let result = capture::save_quality(&img, &path, 90);
                assert!(result.is_ok());
                times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            let (p50, p95, p99, max) = stats(times);
            println!(
                "PERF save {w}x{h} {ext} scope=component samples={iters} p50_ms={p50:.3} p95_ms={p95:.3} p99_ms={p99:.3} max_ms={max:.3}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
fn bench_resources() {
    let g0 = gdi_count();
    let m0 = private_bytes();
    let ctx = Context::default();
    toolbar::setup(&ctx);
    let mut state = State::idle(Preferences::default());
    let mut time = 0.0;
    for _ in 0..200 {
        let _ = frame_once(&ctx, &mut state, time, (850., 480.));
        time += 1. / 60.;
    }
    let g1 = gdi_count();
    let m1 = private_bytes();
    for _ in 0..40 {
        let b = Bitmap::new(1920, 1080).unwrap();
        std::hint::black_box(&b);
        drop(b);
    }
    let g2 = gdi_count();
    let m2 = private_bytes();
    println!(
        "PERF resource scope=component toolbar200_samples=200 bitmap40_samples=40 toolbar_gdi_delta={} toolbar_ram_delta_kb={} bitmap_gdi_delta={} bitmap_ram_delta_kb={} gdi_start={g0} gdi_after_frames={g1} gdi_after_bitmaps={g2} ram_start_kb={} ram_after_frames_kb={} ram_after_bitmaps_kb={}",
        g1 as i64 - g0 as i64,
        (m1 as i64 - m0 as i64) / 1024,
        g2 as i64 - g1 as i64,
        (m2 as i64 - m1 as i64) / 1024,
        m0 / 1024,
        m1 / 1024,
        m2 / 1024
    );
}
fn bench_all() {
    bench_startup();
    let mut idle = State {
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        ..State::idle(Preferences::default())
    };
    bench_state("idle_photo", &mut idle, 90);
    let mut recording = State {
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        selecting: false,
        mode: crate::Mode::Video,
        status: Some(crate::ui::toolbar::Snapshot {
            elapsed: Duration::from_secs(12),
            paused: false,
            stopped: false,
            stage: Default::default(),
        }),
        ..State::idle(Preferences::default())
    };
    bench_state("recording_active", &mut recording, 90);
    let mut panel = State {
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        panel: Panel::Settings,
        ..State::idle(Preferences::default())
    };
    bench_state("panel_settings", &mut panel, 60);
    let mut notice = State {
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        notices: vec![crate::ui::toolbar::tests::notice("Saved", "PNG", false)],
        ..State::idle(Preferences::default())
    };
    bench_state("notice", &mut notice, 60);
    bench_capture();
    bench_resources();
}
#[test]
fn perf_acceptance() {
    if std::env::var_os("RUST_SHOT_PERF").is_none() {
        return;
    }
    bench_all();
}

use super::encode::{encode, encode_stats};
use super::Control;
use crate::settings::Settings;
use crate::Region;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn temp_path(ext: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "rust-shot-recperf-{}-{}.{ext}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ))
}
fn ffmpeg_available() -> bool {
    Command::new("ffmpeg.exe")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
fn fill_pattern(frame: &mut crate::platform::bitmap::Bitmap, w: usize, h: usize, n: u64) {
    let pixels = frame.pixels();
    for y in 0..h {
        let base = y * w;
        let row = ((y as u64 + n * 37) % 255) as u32;
        for x in 0..w {
            let v = ((x as u64 * 13 + n * 17) % 255) as u32;
            pixels[base + x] = (row << 16) | (v << 8) | ((x + y) as u32 & 255) | 0xff00_0000;
        }
    }
}
#[test]
fn perf_encode_pipeline() {
    if std::env::var_os("RUST_SHOT_PERF").is_none() {
        return;
    }
    if !ffmpeg_available() {
        println!("PERF encode scope=component SKIP reason=ffmpeg_missing");
        return;
    }
    bench_encode_pipeline();
    bench_raw_encoders();
}
fn bench_encode_pipeline() {
    let (w, h) = (1920i32, 1080i32);
    let path = temp_path("mp4");
    let ctl = Control::default();
    let c = ctl.clone();
    let (tx, rx) = mpsc::channel();
    let (stop_tx, stop_rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        rx.recv_timeout(Duration::from_secs(10)).unwrap();
        std::thread::sleep(Duration::from_millis(1000));
        c.stop();
        let _ = stop_tx.send(Instant::now());
    });
    let start = Instant::now();
    let mut grabs = 0u64;
    let settings = Settings::default();
    let (result, stats) = encode_stats(
        Region { x: 0, y: 0, w, h },
        &path,
        ctl.clone(),
        &settings,
        crate::i18n::Language::Vi.text(),
        |frame| {
            if grabs == 0 {
                let _ = tx.send(());
            }
            fill_pattern(frame, w as usize, h as usize, grabs);
            grabs += 1;
            true
        },
    );
    let finished = Instant::now();
    let wall = finished.duration_since(start).as_secs_f64() * 1000.0;
    worker.join().unwrap();
    let recorded_ms = ctl.snapshot().elapsed.as_secs_f64() * 1000.0;
    let finalize_ms = stop_rx
        .try_recv()
        .ok()
        .map(|t| finished.saturating_duration_since(t).as_secs_f64() * 1000.0)
        .unwrap_or_else(|| (wall - recorded_ms).max(0.));
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    println!(
        "PERF encode pipeline scope=component ok={} wall_ms={wall:.1} recorded_ms={recorded_ms:.1} finalize_ms={finalize_ms:.1} grabs={grabs} frames={} dropped={} skipped={} size_bytes={size}",
        result.is_ok(),
        stats.frames,
        stats.dropped,
        stats.skipped
    );
    let _ = std::fs::remove_file(&path);
}
fn bench_raw_encoders() {
    let (w, h) = (1920i32, 1080i32);
    for (name, extra) in [
        ("libx264", vec!["-preset", "veryfast"]),
        ("h264_nvenc", vec!["-preset", "p4", "-rc", "vbr"]),
        ("h264_qsv", vec!["-preset", "veryfast"]),
        ("h264_amf", vec!["-preset", "veryfast"]),
        ("h264_mf", vec!["-preset", "veryfast"]),
    ] {
        let mut args: Vec<String> = [
            "-hide_banner",
            "-loglevel",
            "info",
            "-benchmark",
            "-nostdin",
            "-f",
            "rawvideo",
            "-pixel_format",
            "bgra",
            "-video_size",
            "1920x1080",
            "-framerate",
            "30",
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            name,
            "-b:v",
            "8000k",
            "-pix_fmt",
            "yuv420p",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        args.extend(extra.into_iter().map(String::from));
        args.extend(["-f", "null", "-"].map(String::from));
        let mut child = match Command::new("ffmpeg.exe")
            .args(&args)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => continue,
        };
        let frame = vec![0x40u8; w as usize * h as usize * 4];
        let mut stdin = child.stdin.take().unwrap();
        let start = Instant::now();
        let mut ok = true;
        for _ in 0..60 {
            if stdin.write_all(&frame).is_err() {
                ok = false;
                break;
            }
        }
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        let wall = start.elapsed().as_secs_f64() * 1000.0;
        let text = String::from_utf8_lossy(&out.stderr);
        let bench_utime = text
            .lines()
            .find_map(|line| {
                let rest = line.trim().strip_prefix("bench:")?;
                rest.split_whitespace()
                    .find_map(|token| token.strip_prefix("utime="))
            })
            .unwrap_or("missing");
        println!(
            "PERF encoder_bench {name} scope=component rc_ok={} pipe_ok={ok} wall_ms={wall:.1} bench_utime={bench_utime}",
            out.status.success()
        );
    }
}
#[test]
fn synthetic_encode_matches_requested_duration_and_frames() {
    if !ffmpeg_available() {
        println!("PERF synthetic_encode scope=synthetic SKIP reason=ffmpeg_missing");
        return;
    }
    let (w, h) = (320i32, 240i32);
    let path = temp_path("mp4");
    let ctl = Control::default();
    let c = ctl.clone();
    let (tx, rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        std::thread::sleep(Duration::from_millis(800));
        c.stop();
    });
    let mut grabs = 0u64;
    let result = encode(
        Region { x: 0, y: 0, w, h },
        &path,
        ctl.clone(),
        &Settings::default(),
        crate::i18n::Language::Vi.text(),
        |frame| {
            if grabs == 0 {
                let _ = tx.send(());
            }
            fill_pattern(frame, w as usize, h as usize, grabs);
            grabs += 1;
            true
        },
    );
    worker.join().unwrap();
    assert!(result.is_ok(), "{:?}", result);
    let probe = Command::new("ffprobe.exe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name,width,height,avg_frame_rate",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1",
        ])
        .arg(&path)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&probe.stdout);
    assert!(text.contains("codec_name=h264"), "{text}");
    assert!(text.contains("width=320"), "{text}");
    assert!(text.contains("height=240"), "{text}");
    let dur: f64 = text
        .lines()
        .find_map(|l| l.strip_prefix("duration="))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.);
    let expected = ctl.snapshot().elapsed.as_secs_f64();
    assert!(
        dur >= expected - 0.2 && dur <= expected + 0.2,
        "duration {dur} expected {expected} grabs {grabs}"
    );
    let _ = std::fs::remove_file(&path);
}

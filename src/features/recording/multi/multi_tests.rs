use super::*;
use crate::core::export::{catalog, Codec, Container, ExportSet, OutputDraft, ProbeCache, RunMode};
use crate::core::export::{plan::PlanInput, resolve, ResolvedPlan};
use crate::features::recording::Control;
use crate::platform::bitmap::Bitmap;
use crate::Region;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

fn set(items: &[(&str, &str)]) -> ExportSet {
    let mut outputs = Vec::new();
    for (i, (preset, suffix)) in items.iter().enumerate() {
        let mut draft = catalog::draft_from_preset(preset, &format!("o{i}"), suffix, true)
            .unwrap_or_else(|| OutputDraft {
                id: format!("o{i}"),
                name: format!("O{i}"),
                ..Default::default()
            });
        draft.follow_source = true;
        draft.width = 320;
        draft.height = 180;
        draft.fps = 30;
        draft.fps_source = false;
        draft.set_comp(crate::core::export::Composition {
            layout: crate::core::export::FrameLayout::Contain,
            ..Default::default()
        });
        draft.encode.video_kbps = 600;
        match *suffix {
            "webm" => {
                draft.encode.container = Container::Webm;
                draft.encode.codec = Codec::Vp9;
            }
            "mkv" => draft.encode.container = Container::Mkv,
            _ => {}
        }
        outputs.push(draft);
    }
    ExportSet {
        template: "test".into(),
        mode: RunMode::Simultaneous,
        outputs,
    }
}

fn plan(dir: &Path, set: ExportSet) -> ResolvedPlan {
    resolve::resolve(
        &set,
        &PlanInput {
            source: Region {
                x: 0,
                y: 0,
                w: 320,
                h: 180,
            },
            sources: Vec::new(),
            source_fps: 30,
            dir: dir.to_path_buf(),
            prefix: "t".into(),
            session: "s".into(),
            probe: ProbeCache::default(),
            source_mode: crate::core::source::SourceMode::Auto,
            merge_layout: crate::core::source::MergeLayout::Grid,
            vi: true,
            intermediate: crate::core::export::Intermediate::Fast,
        },
    )
    .unwrap()
}

fn paint(bitmap: &mut Bitmap, tick: u32) {
    let x0 = (tick * 4) % 280;
    let pixels = bitmap.pixels();
    for y in 0..180usize {
        for x in 0..320usize {
            let base = if ((x0 as usize)..(x0 as usize + 40)).contains(&x) {
                0x00FF_FFFFu32
            } else {
                0x0020_3040
            };
            pixels[y * 320 + x] = base ^ ((y as u32 & 0x1F) << 8);
        }
    }
}

fn run_for(plan: ResolvedPlan, millis: u64) -> SessionOutcome {
    let control = Control::default();
    let stop = control.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut ready = Some(tx);
    let stopper = thread::spawn(move || {
        let _ = rx.recv_timeout(std::time::Duration::from_secs(15));
        thread::sleep(Duration::from_millis(millis));
        stop.stop();
    });
    let mut tick = 0u32;
    let text = *crate::i18n::Language::Vi.text();
    let statuses = statuses(&plan);
    let out = run(plan, control, statuses, text, |bmp| {
        tick += 1;
        paint(bmp, tick);
        if let Some(tx) = ready.take() {
            let _ = tx.send(());
        }
        true
    });
    drop(ready);
    stopper.join().unwrap();
    out
}

#[test]
fn capture_failure_is_not_overwritten_by_branch_join() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-multi-capture-fail-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let plan = plan(&dir, set(&[("youtube.low", "one"), ("youtube.low", "two")]));
    let control = Control::default();
    let statuses = statuses(&plan);
    let text = *crate::i18n::Language::Vi.text();
    let mut tick = 0u32;
    let out = run_sources(plan, control, statuses.clone(), text, |_, bmp| {
        tick += 1;
        if tick > 30 {
            return false;
        }
        paint(bmp, tick);
        true
    });
    assert_eq!(out.saved(), 0, "{:?}", out.outputs);
    assert_eq!(out.outputs.len(), 2);
    for result in &out.outputs {
        assert_eq!(result.state, BranchState::Failed);
        assert_eq!(result.error.as_deref(), Some(text.read_fail));
        assert!(result.recoverable);
    }
    assert!(out.interrupted);
    assert!(statuses
        .lock()
        .unwrap()
        .iter()
        .all(|s| s.state == BranchState::Failed));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn synthetic_single_branch_writes_a_valid_file() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-multi1-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let plan = plan(&dir, set(&[("youtube.low", "one")]));
    let out = run_for(plan, 1000);
    assert_eq!(out.outputs.len(), 1);
    assert_eq!(out.saved(), 1, "{:?}", out.outputs[0].error);
    let file = &out.outputs[0].path;
    assert!(file.is_file());
    assert!(std::fs::metadata(file).unwrap().len() > 1024);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn publish_never_overwrites() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-publish-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let wanted = dir.join("clip.mp4");
    std::fs::write(&wanted, b"old").unwrap();
    let temp = dir.join(".clip.part.mp4");
    std::fs::write(&temp, b"new").unwrap();
    let published = publish(&temp, &wanted).unwrap();
    assert_eq!(published, dir.join("clip-2.mp4"));
    assert_eq!(std::fs::read(&wanted).unwrap(), b"old");
    assert_eq!(std::fs::read(&published).unwrap(), b"new");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn failed_spawn_marks_every_branch_and_returns() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-multi-spawn-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut plan = plan(&dir, set(&[("youtube.low", "one")]));
    plan.outputs[0].graph = "not-a-graph".into();
    let out = run_for(plan, 400);
    assert_eq!(out.saved(), 0);
    assert!(out.outputs[0].error.is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn failed_spawn_marks_every_branch_status_failed() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-multi-status-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut plan = plan(&dir, set(&[("youtube.low", "one"), ("youtube.low", "two")]));
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, b"x").unwrap();
    plan.outputs[1].final_path = blocker.join("bad.mp4");
    let control = Control::default();
    let st = statuses(&plan);
    let out = run(
        plan,
        control,
        st.clone(),
        *crate::i18n::Language::Vi.text(),
        |_| true,
    );
    assert_eq!(out.saved(), 0);
    assert!(out.outputs.iter().all(|o| o.state == BranchState::Failed));
    assert!(st
        .lock()
        .unwrap()
        .iter()
        .all(|s| s.state == BranchState::Failed));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore]
fn three_real_encoders_while_recording() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-multi3-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let plan = plan(
        &dir,
        set(&[
            ("youtube.low", "mp4"),
            ("tiktok.low", "mkv"),
            ("x.low", "webm"),
        ]),
    );
    let out = run_for(plan, 1600);
    assert_eq!(out.saved(), 3, "{:?}", out.outputs);
    for result in &out.outputs {
        let probe = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_name,width,height",
                "-show_entries",
                "format=duration",
                "-of",
                "default=noprint_wrappers=1",
            ])
            .arg(&result.path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&probe.stdout);
        let ext = result.path.extension().unwrap().to_string_lossy();
        let want = if ext == "webm" { "vp9" } else { "h264" };
        assert!(text.contains(want), "{ext}: {text}");
        assert!(text.contains("width=320"), "{text}");
        let dur: f64 = text
            .lines()
            .find_map(|l| l.strip_prefix("duration="))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.);
        assert!((1.0..=2.6).contains(&dur), "duration {dur} for {ext}");
    }
    if std::env::var_os("RUST_SHOT_KEEP").is_some() {
        println!("KEPT {}", dir.display());
    } else {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

fn probe(path: &Path) -> String {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_name,width,height,pix_fmt",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1",
        ])
        .arg(path)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn duration_of(text: &str) -> f64 {
    text.lines()
        .find_map(|l| l.strip_prefix("duration="))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.)
}

#[test]
#[ignore]
fn real_export_three_compositions_including_off_canvas() {
    use crate::core::export::{Background, Composition, FrameLayout};
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-comp-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut items = set(&[
        ("youtube.low", "wide"),
        ("tiktok.low", "vert"),
        ("x.low", "square"),
    ]);
    items.outputs[0].follow_source = false;
    items.outputs[0].width = 320;
    items.outputs[0].height = 180;
    items.outputs[0].set_comp(Composition {
        layout: FrameLayout::Contain,
        background: Background::Solid {
            color: [17, 24, 39],
        },
        ..Default::default()
    });
    items.outputs[1].follow_source = false;
    items.outputs[1].width = 180;
    items.outputs[1].height = 320;
    items.outputs[1].set_comp(Composition {
        layout: FrameLayout::Contain,
        background: Background::Blur { amount: 12. },
        ..Default::default()
    });
    items.outputs[2].follow_source = false;
    items.outputs[2].width = 180;
    items.outputs[2].height = 180;
    items.outputs[2].set_comp(Composition {
        layout: FrameLayout::Free,
        zoom: 1.0,
        offset: [-3.0, 0.0],
        background: Background::Gradient {
            a: [67, 56, 202],
            b: [251, 113, 133],
        },
        snap: true,
        ..Default::default()
    });
    let plan = plan(&dir, items);
    let out = run_for(plan, 1200);
    assert_eq!(out.saved(), 3, "{:?}", out.outputs);
    for result in &out.outputs {
        let text = probe(&result.path);
        let dur = duration_of(&text);
        assert!((1.0..=2.6).contains(&dur), "duration {dur}: {text}");
        assert!(text.contains("codec_name=h264"), "{text}");
    }
    if std::env::var_os("RUST_SHOT_KEEP").is_some() {
        println!("KEPT {}", dir.display());
    } else {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
#[ignore]
fn real_export_alpha_is_decodable() {
    use crate::core::export::{Background, Codec, Composition, Container, FrameLayout};
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-alpha-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut items = set(&[("youtube.low", "alpha")]);
    items.outputs[0].follow_source = false;
    items.outputs[0].width = 180;
    items.outputs[0].height = 320;
    items.outputs[0].encode.container = Container::Webm;
    items.outputs[0].encode.codec = Codec::Vp9;
    items.outputs[0].set_comp(Composition {
        layout: FrameLayout::Contain,
        background: Background::Transparent,
        ..Default::default()
    });
    let plan = plan(&dir, items);
    let out = run_for(plan, 1000);
    assert_eq!(out.saved(), 1, "{:?}", out.outputs[0].error);
    let path = &out.outputs[0].path;
    let raw_path = dir.join("frame.rgba");
    let status = Command::new("ffmpeg")
        .creation_flags(0x08000000)
        .args(["-v", "error", "-y", "-c:v", "libvpx-vp9", "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgba"])
        .arg(&raw_path)
        .status()
        .unwrap();
    assert!(status.success(), "decode failed");
    let raw = std::fs::read(&raw_path).unwrap();
    assert!(raw.len() > 1000, "short decode: {}", raw.len());
    let mut zeros = 0usize;
    let mut full = 0usize;
    for i in (3..raw.len()).step_by(4) {
        match raw[i] {
            0 => zeros += 1,
            255 => full += 1,
            _ => {}
        }
    }
    assert!(zeros > 100, "no transparent pixels: {zeros}");
    assert!(full > 100, "no opaque pixels: {full}");
    if std::env::var_os("RUST_SHOT_KEEP").is_some() {
        println!("KEPT {}", dir.display());
    } else {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

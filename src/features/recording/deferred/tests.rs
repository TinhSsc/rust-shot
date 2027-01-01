use super::*;
use crate::core::export::{catalog, ExportSet, OutputDraft, ProbeCache};
use crate::core::export::{plan::PlanInput, resolve};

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

fn make_plan(dir: &std::path::Path, suffix: &str, mode: RunMode) -> ResolvedPlan {
    let mut a = catalog::draft_from_preset("youtube.low", "a", "one", true).unwrap();
    a.follow_source = true;
    a.fps = 30;
    a.fps_source = false;
    a.encode.video_kbps = 600;
    let mut b = OutputDraft {
        id: "b".into(),
        name: "B".into(),
        follow_source: true,
        fps: 30,
        fps_source: false,
        ..Default::default()
    };
    b.encode.video_kbps = 600;
    b.encode.container = Container::Mkv;
    b.encode.codec = Codec::H264;
    b.file.suffix = "two".into();
    let set = ExportSet {
        template: "deferred".into(),
        mode,
        outputs: vec![a, b],
    };
    resolve::resolve(
        &set,
        &PlanInput {
            source: crate::Region {
                x: 0,
                y: 0,
                w: 320,
                h: 180,
            },
            sources: Vec::new(),
            source_fps: 30,
            dir: dir.join("out"),
            prefix: "d".into(),
            session: suffix.into(),
            probe: ProbeCache::default(),
            source_mode: crate::core::source::SourceMode::Auto,
            merge_layout: crate::core::source::MergeLayout::Grid,
            vi: true,
            intermediate: crate::core::export::Intermediate::Fast,
        },
    )
    .unwrap()
}

#[test]
fn source_then_convert_end_to_end() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-deferred-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("cfg");
    let _env = crate::core::export::env_lock();
    let _cfg = crate::core::export::set_config_dir(&cfg);
    let plan = make_plan(&dir, "dsess", RunMode::Deferred);
    let control = Control::default();
    let stop = control.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut ready = Some(tx);
    let stopper = std::thread::spawn(move || {
        let _ = rx.recv_timeout(std::time::Duration::from_secs(15));
        std::thread::sleep(std::time::Duration::from_millis(900));
        stop.stop();
    });
    let mut tick = 0u32;
    let statuses = statuses(&plan);
    let out = record_with_keep(
        plan,
        control,
        statuses,
        *crate::i18n::Language::Vi.text(),
        |bmp| {
            tick += 1;
            paint(bmp, tick);
            if let Some(tx) = ready.take() {
                let _ = tx.send(());
            }
            true
        },
        KeepSource::Manual,
    );
    drop(ready);
    stopper.join().unwrap();
    let source = out.source.clone().expect("source retained when kept");
    assert_eq!(out.saved(), 2, "{:?}", out.outputs);
    assert!(source.is_file());
    assert!(source.with_file_name("plan.json").is_file());
    for output in &out.outputs {
        assert!(output.path.is_file(), "{:?}", output);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn source_output_rounds_odd_dimensions_to_even_and_keeps_origin() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-deferred-size-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let plan = make_plan(&dir, "odd", RunMode::Deferred);
    let cases = [
        (
            crate::Region {
                x: -15,
                y: 7,
                w: 319,
                h: 179,
            },
            320,
            180,
        ),
        (
            crate::Region {
                x: 3,
                y: 4,
                w: 640,
                h: 360,
            },
            640,
            360,
        ),
        (
            crate::Region {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            2,
            2,
        ),
        (
            crate::Region {
                x: 9,
                y: 11,
                w: 0,
                h: -5,
            },
            2,
            2,
        ),
    ];
    for (source, want_w, want_h) in cases {
        let mut plan = plan.clone();
        plan.source = source;
        let out = source_output(&plan, &dir, &dir.join("source.mp4")).unwrap();
        assert_eq!((out.width, out.height), (want_w, want_h), "{source:?}");
        assert_eq!(out.width % 2, 0);
        assert_eq!(out.height % 2, 0);
        assert_eq!(out.final_path, dir.join("source.mp4"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

use super::*;
use crate::core::export::validate;
use std::path::Path;

fn source(w: i32, h: i32) -> Region {
    Region { x: 0, y: 0, w, h }
}

#[test]
fn gif_single_source_queues_silent_palette_conversion() {
    let mut set = ExportSet::default();
    set.outputs[0].encode.container = Container::Gif;
    let plan = resolve(&set, &input(Path::new("."))).unwrap();
    assert_eq!(plan.mode, RunMode::Deferred);
    let output = &plan.outputs[0];
    assert!(!output.audio);
    assert!(output.graph.contains("paletteuse"));
    assert!(output
        .convert_args(Path::new("sample.mp4"))
        .iter()
        .any(|s| s == "gif"));
}

fn input(dir: &Path) -> PlanInput {
    PlanInput {
        source: source(1920, 1080),
        sources: Vec::new(),
        source_fps: 30,
        dir: dir.to_path_buf(),
        prefix: "rust-shot".into(),
        session: "20261214-103000-a7".into(),
        probe: ProbeCache::default(),
        source_mode: crate::core::source::SourceMode::Auto,
        merge_layout: crate::core::source::MergeLayout::Grid,
        vi: true,
        intermediate: crate::core::export::Intermediate::Fast,
    }
}

fn set3() -> ExportSet {
    let mut a =
        crate::core::export::catalog::draft_from_preset("youtube.high", "youtube", "youtube", true)
            .unwrap();
    a.set_comp(Composition {
        layout: FrameLayout::Contain,
        ..Default::default()
    });
    let mut b =
        crate::core::export::catalog::draft_from_preset("tiktok.high", "tiktok", "tiktok", true)
            .unwrap();
    b.set_comp(Composition {
        layout: FrameLayout::Contain,
        background: Background::Blur { amount: 12. },
        ..Default::default()
    });
    let mut c = OutputDraft {
        id: "square".into(),
        name: "Vuông".into(),
        follow_source: false,
        width: 1080,
        height: 1080,
        fps: 30,
        fps_source: false,
        ..Default::default()
    };
    c.encode.video_kbps = 6000;
    c.file.suffix = "square".into();
    c.set_comp(Composition {
        layout: FrameLayout::Contain,
        ..Default::default()
    });
    ExportSet {
        template: "test".into(),
        mode: RunMode::Simultaneous,
        outputs: vec![a, b, c],
    }
}

#[test]
fn resolve_three_outputs_with_names_and_args() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let plan = resolve(&set3(), &input(&dir)).unwrap();
    assert_eq!(plan.outputs.len(), 3);
    assert_eq!(plan.capture_fps, 30);
    let a = &plan.outputs[0];
    assert_eq!((a.width, a.height, a.fps, a.gop), (1920, 1080, 30, 60));
    assert_eq!(a.encoder, "libx264");
    let b = &plan.outputs[1];
    assert_eq!((b.width, b.height), (606, 1080));
    assert!(b.graph.contains("boxblur"));
    let c = &plan.outputs[2];
    assert_eq!((c.width, c.height), (1080, 1080));
    let names: Vec<_> = plan
        .outputs
        .iter()
        .map(|o| {
            o.final_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names[0], "rust-shot-20261214-103000-a7-1-youtube.mp4");
    assert_eq!(names[1], "rust-shot-20261214-103000-a7-2-tiktok.mp4");
    assert_eq!(names[2], "rust-shot-20261214-103000-a7-3-square.mp4");
    let args = a.ffmpeg_args();
    assert!(args.contains(&"rawvideo".into()));
    assert!(args.contains(&"libx264".into()));
    assert!(args.contains(&"+faststart".into()));
    assert!(args.contains(&"-filter_complex".into()));
    assert!(args.contains(&"[out]".into()));
    assert_eq!(args.last().unwrap(), &a.temp.display().to_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn resolve_blocks_bad_fps_and_keeps_unique_names() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve2-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut set = set3();
    set.outputs[0].fps_source = false;
    set.outputs[0].fps = 60;
    let err = resolve(&set, &input(&dir)).unwrap_err();
    assert!(err
        .iter()
        .any(|i| i.code == validate::IssueCode::FpsAboveSource(30)));

    set.outputs[0].fps = 30;
    for o in &mut set.outputs {
        o.file.name = "{session}.{ext}".into();
    }
    let plan = resolve(&set, &input(&dir)).unwrap();
    let names: std::collections::BTreeSet<_> =
        plan.outputs.iter().map(|o| o.final_path.clone()).collect();
    assert_eq!(names.len(), 3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn alpha_flag_follows_container_and_background() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve3-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut set = set3();
    set.outputs.truncate(1);
    set.outputs[0].set_comp(Composition {
        layout: FrameLayout::Contain,
        background: Background::Transparent,
        ..Default::default()
    });
    set.outputs[0].encode.container = Container::Webm;
    set.outputs[0].encode.codec = Codec::Vp9;
    let plan = resolve(&set, &input(&dir)).unwrap();
    assert!(plan.outputs[0].alpha);
    assert!(plan.outputs[0].graph.contains("yuva420p"));
    assert!(plan.outputs[0].graph.contains("colorchannelmixer=aa=0"));
    assert!(plan.outputs[0]
        .ffmpeg_args()
        .contains(&"-auto-alt-ref".into()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn estimate_and_sanitising() {
    assert!((estimate_mb_per_min(23_000) - 172.5).abs() < 0.01);
    assert_eq!(
        file_stem("{session}-{suffix}.{ext}", "p", "s", "tiktok", 0, "TikTok"),
        "s-tiktok"
    );
    assert_eq!(file_stem("", "", "s", "a/b", 0, "x"), "s-a-b");
    assert_eq!(file_stem("CON", "", "s", "x", 0, "y"), "file-CON");
    assert_eq!(file_stem("", "", "s", "CON", 0, "x"), "s-CON");
    assert_eq!(file_stem("{bogus}", "", "s", "x", 0, "y"), "{bogus}");
}

#[test]
fn multi_source_rules_cover_auto_separate_merged_both() {
    use crate::core::source::SourceMode;
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-multi-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for n in 0..=4usize {
        let sources: Vec<Region> = (0..n).map(|i| source(100 + i as i32 * 10, 80)).collect();
        for mode in [
            SourceMode::Auto,
            SourceMode::Separate,
            SourceMode::Merged,
            SourceMode::Both,
        ] {
            let mut set = set3();
            set.outputs.truncate(1);
            let mut inp = input(&dir);
            inp.sources = if n == 0 { Vec::new() } else { sources.clone() };
            if n == 0 {
                inp.source = source(0, 0);
            }
            inp.source_mode = mode;
            let result = resolve(&set, &inp);
            if n == 0 {
                let err = result.unwrap_err();
                assert!(err.iter().any(|i| i.code == validate::IssueCode::NoSources));
                continue;
            }
            let expected = match mode {
                SourceMode::Auto | SourceMode::Merged => 1,
                SourceMode::Separate => n,
                SourceMode::Both if n == 1 => 1,
                SourceMode::Both => n + 1,
            };
            if expected > 3 {
                let err = result.unwrap_err();
                assert!(err
                    .iter()
                    .any(|i| i.code == validate::IssueCode::TooManyOutputs));
                continue;
            }
            let plan = result.unwrap();
            assert_eq!(plan.outputs.len(), expected, "n={n} mode={mode:?}");
            assert_eq!(plan.sources.len(), n);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn multi_source_over_limit_reports_too_many_outputs() {
    use crate::core::source::SourceMode;
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-over-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut set = set3();
    set.outputs.truncate(1);
    set.outputs[0].fps = 30;
    set.outputs[0].fps_source = true;
    let mut inp = input(&dir);
    inp.sources = (0..4).map(|i| source(100 + i, 80)).collect();
    inp.source_mode = SourceMode::Both;
    let err = resolve(&set, &inp).unwrap_err();
    assert!(err
        .iter()
        .any(|i| i.code == validate::IssueCode::TooManyOutputs));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn i18n_merged_output_name_follows_language() {
    use crate::core::source::SourceMode;
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-i18n-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut set = set3();
    set.outputs.truncate(1);
    let mut inp = input(&dir);
    inp.sources = vec![source(100, 80), source(120, 90)];
    inp.source_mode = SourceMode::Auto;
    inp.vi = false;
    let plan = resolve(&set, &inp).unwrap();
    assert_eq!(plan.outputs[0].name, "YouTube (merged)");
    inp.vi = true;
    let plan = resolve(&set, &inp).unwrap();
    assert_eq!(plan.outputs[0].name, "YouTube (gộp)");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_mode_prefers_simultaneous_only_with_verified_gpu() {
    let dir = std::env::temp_dir().to_path_buf();
    let mut inp = input(&dir);
    inp.probe = ProbeCache::default();
    assert_eq!(decide_auto_mode(&inp, 1), RunMode::Deferred);
    inp.probe.checked = true;
    inp.probe.nvenc = true;
    assert_eq!(decide_auto_mode(&inp, 1), RunMode::Simultaneous);
}

#[test]
fn default_set_resolves_to_source_frame_with_standard_quality() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-default-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut inp = input(&dir);
    inp.source = source(1280, 720);
    inp.source_fps = 60;
    let plan = resolve(&ExportSet::default(), &inp).unwrap();
    assert_eq!(plan.outputs.len(), 1);
    let out = &plan.outputs[0];
    assert_eq!((out.width, out.height, out.fps), (1280, 720, 60));
    assert_eq!(out.codec, Codec::H264);
    assert_eq!(out.container, Container::Mp4);
    assert_eq!(
        out.video_kbps,
        Quality::Standard
            .verified_kbps(1280, 720, 60, Codec::H264, "libx264")
            .unwrap()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ratio_outputs_derive_frame_and_never_upscale() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-resolve-ratio-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut portrait = OutputDraft {
        id: "vertical".into(),
        name: "Vertical".into(),
        ratio: "9:16".into(),
        follow_source: true,
        ..Default::default()
    };
    portrait.file.suffix = "vertical".into();
    let mut wide = OutputDraft {
        id: "wide".into(),
        name: "Wide".into(),
        ratio: "16:9".into(),
        follow_source: true,
        ..Default::default()
    };
    wide.file.suffix = "wide".into();
    let set = ExportSet {
        template: String::new(),
        mode: RunMode::Simultaneous,
        outputs: vec![portrait, wide],
    };
    let mut inp = input(&dir);
    inp.source = source(1000, 800);
    let plan = resolve(&set, &inp).unwrap();
    assert_eq!((plan.outputs[0].width, plan.outputs[0].height), (450, 800));
    assert_eq!((plan.outputs[1].width, plan.outputs[1].height), (1000, 562));
    for out in &plan.outputs {
        assert!(out.width <= 1000 && out.height <= 800);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

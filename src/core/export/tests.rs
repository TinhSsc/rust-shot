use super::*;

#[test]
fn config_roundtrip_and_apply() {
    let mut c = ExportConfig::default();
    c.draft.outputs[0].encode.video_kbps = 6000;
    let json = serde_json::to_string(&c).unwrap();
    let back: ExportConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(back.draft.outputs[0].encode.video_kbps, 6000);
    assert!(back.applied.is_none());

    let mut multi = ExportSet::default();
    multi.outputs.push(OutputDraft {
        id: "b".into(),
        name: "TikTok".into(),
        file: FileDraft {
            suffix: "tiktok".into(),
            ..Default::default()
        },
        ..Default::default()
    });
    c.draft = multi;
    assert!(c.apply().is_empty());
    assert!(c.applied.is_some());
    assert_eq!(c.applied_outputs(), 2);
    c.draft.outputs[0].width = 1000;
    c.discard();
    assert_eq!(c.draft.outputs[0].width, 1920);
}

#[test]
fn apply_keeps_old_set_on_error() {
    let mut c = ExportConfig::default();
    assert!(c.apply().is_empty());
    let before = c.applied.clone();
    c.draft.outputs[0].fps = 0;
    assert!(!c.apply().is_empty());
    assert_eq!(c.applied, before);
}

#[test]
fn v1_config_migrates_placement_without_losing_it() {
    let mut cover = OutputDraft {
        fit: Fit::Cover,
        anchor: [0.5, 0.5],
        composition: None,
        ..Default::default()
    };
    cover.migrate();
    let c = cover.comp();
    assert_eq!(c.layout, FrameLayout::Fill);
    assert!(!c.background.is_transparent());

    let mut blur = OutputDraft {
        fit: Fit::Blur,
        anchor: [0.5, 0.5],
        composition: None,
        ..Default::default()
    };
    blur.migrate();
    assert_eq!(blur.comp().layout, FrameLayout::Contain);
    assert!(matches!(blur.comp().background, Background::Blur { .. }));

    let mut off = OutputDraft {
        fit: Fit::Contain,
        anchor: [1.0, 1.0],
        composition: None,
        ..Default::default()
    };
    off.migrate();
    assert_eq!(off.comp().layout, FrameLayout::Free);
    assert!(off.comp().offset[0] > 0.0 && off.comp().offset[1] > 0.0);

    let mut keep = OutputDraft {
        composition: Some(Composition {
            layout: FrameLayout::Top,
            ..Default::default()
        }),
        fit: Fit::Cover,
        ..Default::default()
    };
    keep.migrate();
    assert_eq!(keep.comp().layout, FrameLayout::Top);
}

#[test]
fn quality_scales_with_pixels_and_maps_levels() {
    let hd = Quality::High.kbps(1920, 1080, 30);
    assert!(Quality::Saving.kbps(1920, 1080, 30) < hd);
    assert!(hd < Quality::VeryHigh.kbps(1920, 1080, 30));
    assert_eq!(Quality::from_level("low"), Quality::Saving);
    assert_eq!(Quality::from_level("very-high"), Quality::VeryHigh);
    assert_eq!(Quality::from_level("nope"), Quality::Custom);
    assert_eq!(Quality::Saving.level(), "low");
}

#[test]
fn env_lock_recovers_from_poison() {
    let _ = std::panic::catch_unwind(|| {
        let _g = ENV_LOCK.lock().unwrap();
        panic!("simulated holder panic");
    });
    assert!(ENV_LOCK.is_poisoned());
    let _guard = env_lock();
    let dir = std::env::temp_dir();
    let prev = std::env::var_os("RUST_SHOT_CONFIG");
    {
        let _cfg = set_config_dir(&dir);
        assert_eq!(
            std::env::var_os("RUST_SHOT_CONFIG"),
            Some(dir.clone().into())
        );
    }
    assert_eq!(std::env::var_os("RUST_SHOT_CONFIG"), prev);
}

#[test]
fn container_codec_pairs() {
    assert!(Container::Mp4.supports(Codec::H264));
    assert!(Container::Mkv.supports(Codec::H264));
    assert!(!Container::Mp4.supports(Codec::Vp9));
    assert!(Container::Webm.supports(Codec::Vp9));
    assert!(!Container::Webm.supports(Codec::H264));
    assert_eq!(Container::Webm.audio_codec(), "libopus");
}

#[test]
fn export_template_management_renames_duplicates_and_applies_default() {
    let mut c = ExportConfig::default();
    assert_eq!(c.draft.mode, RunMode::Auto);
    assert!(!c.template_exists("Mine"));
    c.draft.outputs[0].encode.video_kbps = 6000;
    c.save_template("Mine");
    assert!(c.template_exists("Mine"));
    let copy = c.duplicate_template("Mine").unwrap();
    assert!(c.template_exists(&copy));
    assert!(c.rename_template(&copy, "Other"));
    assert!(c.template_exists("Other"));
    assert!(!c.rename_template("Other", "Mine"));
    c.default_template = "Other".into();
    c.applied = None;
    c.draft.outputs[0].encode.video_kbps = 1234;
    c.apply_default_template();
    assert_eq!(c.draft.template, "Other");
    let saved = c.applied.clone();
    c.draft.outputs[0].encode.video_kbps = 9999;
    c.apply_default_template();
    assert_ne!(c.applied, Some(c.draft.clone()));
    assert_eq!(c.applied, saved);
    c.delete_template("Other");
    assert!(c.default_template.is_empty());
}

#[test]
fn i18n_duplicate_template_suffix_follows_language() {
    let mut c = ExportConfig::default();
    c.save_template("Mine");
    assert_eq!(
        c.duplicate_template_lang("Mine", false).unwrap(),
        "Mine (copy)"
    );
    assert_eq!(
        c.duplicate_template_lang("Mine", true).unwrap(),
        "Mine (bản sao)"
    );
    let mut d = ExportConfig::default();
    d.save_template("Mine");
    assert_eq!(d.duplicate_template("Mine").unwrap(), "Mine (bản sao)");
}

#[test]
fn i18n_default_template_applies_localized_output_names() {
    let mut c = ExportConfig {
        default_template: "Một lần quay · Ba tỷ lệ".into(),
        ..Default::default()
    };
    c.apply_default_template_lang(false);
    assert_eq!(c.draft.outputs[2].name, "Square");
    assert_eq!(c.draft.template, "Một lần quay · Ba tỷ lệ");
}

#[test]
fn quick_quality_uses_verified_table_and_reports_missing_combinations() {
    assert!(Quality::High
        .verified_kbps(1920, 1080, 30, Codec::H264, "libx264")
        .is_some());
    assert!(Quality::Saving.kbps(1920, 1080, 30) < Quality::High.kbps(1920, 1080, 30));
    assert_eq!(
        Quality::High.verified_kbps(1920, 1080, 120, Codec::H264, "libx264"),
        None
    );
    assert_eq!(
        Quality::Custom.verified_kbps(1920, 1080, 30, Codec::H264, "libx264"),
        None
    );
}

#[test]
fn default_output_is_standard_source_mp4() {
    let set = ExportSet::default();
    assert_eq!(set.outputs.len(), 1);
    let out = &set.outputs[0];
    assert_eq!(out.quality, Quality::Standard);
    assert!(out.follow_source);
    assert_eq!(out.ratio, "source");
    assert!(out.fps_source);
    assert_eq!(out.encode.container, Container::Mp4);
    assert_eq!(out.encode.codec, Codec::H264);
    assert_eq!(Quality::default(), Quality::Standard);
}

#[test]
fn quick_quality_applies_to_all_enabled_and_reports_custom_on_mismatch() {
    let mut set = ExportSet::default();
    set.outputs.push(OutputDraft {
        id: "b".into(),
        name: "TikTok".into(),
        file: FileDraft {
            suffix: "tiktok".into(),
            ..Default::default()
        },
        ..Default::default()
    });
    set.outputs[1].enabled = false;
    set.set_quality(None, Quality::High, Some((1920, 1080)), 30);
    assert_eq!(set.outputs[0].quality, Quality::High);
    assert_eq!(set.outputs[1].quality, Quality::Standard);
    assert_eq!(set.common_quality(), Quality::High);

    set.outputs[1].enabled = true;
    assert_eq!(set.common_quality(), Quality::Custom);
    set.set_quality(None, Quality::Saving, Some((1920, 1080)), 30);
    assert_eq!(set.common_quality(), Quality::Saving);
    set.outputs[0].encode.video_kbps += 500;
    assert_eq!(set.common_quality(), Quality::Saving);
    set.outputs[0].mark_custom();
    assert_eq!(set.common_quality(), Quality::Custom);
}

#[test]
fn quality_presets_map_crf_and_keep_other_fields() {
    let mut out = OutputDraft {
        follow_source: false,
        width: 1080,
        height: 1920,
        fps: 60,
        fps_source: false,
        encode: EncodeDraft {
            rate: RateControl::Crf(23),
            ..Default::default()
        },
        ..Default::default()
    };
    out.apply_quality(Quality::High, Some((1080, 1920)), 60);
    assert_eq!(out.quality, Quality::High);
    assert_eq!(out.encode.rate, RateControl::Crf(20));
    assert_eq!((out.width, out.height, out.fps), (1080, 1920, 60));
    assert_eq!(out.encode.container, Container::Mp4);
    out.apply_quality(Quality::VeryHigh, Some((1080, 1920)), 60);
    assert_eq!(out.encode.rate, RateControl::Crf(18));
    assert_eq!(Quality::High.crf(Codec::Vp9), Some(28));
}

fn test_input(dir: &std::path::Path) -> crate::core::export::resolve::PlanInput {
    crate::core::export::resolve::PlanInput {
        source: crate::Region {
            x: 0,
            y: 0,
            w: 1920,
            h: 1080,
        },
        sources: Vec::new(),
        source_fps: 30,
        dir: dir.to_path_buf(),
        prefix: "rust-shot".into(),
        session: "20261214-103000-a7".into(),
        probe: ProbeCache::default(),
        source_mode: crate::core::source::SourceMode::Auto,
        merge_layout: crate::core::source::MergeLayout::Grid,
        vi: true,
        intermediate: Intermediate::Fast,
    }
}

#[test]
fn quality_extreme_and_lossless_use_crf_without_touching_verified_table() {
    assert!(Quality::High
        .verified_kbps(1920, 1080, 30, Codec::H264, "libx264")
        .is_some());
    assert_eq!(
        Quality::Extreme.verified_kbps(1920, 1080, 30, Codec::H264, "libx264"),
        None
    );
    assert_eq!(
        Quality::Lossless.verified_kbps(1920, 1080, 30, Codec::H264, "libx264"),
        None
    );
    assert_eq!(Quality::Extreme.crf(Codec::H264), Some(12));
    assert_eq!(Quality::Extreme.crf(Codec::Vp9), Some(17));
    assert_eq!(Quality::Lossless.crf(Codec::H264), Some(0));
    assert_eq!(Quality::from_level("extreme"), Quality::Extreme);
    assert_eq!(Quality::from_level("lossless"), Quality::Lossless);
    assert_eq!(Quality::Extreme.level(), "extreme");
    assert_eq!(Quality::Lossless.level(), "lossless");
    assert_eq!(Quality::all_quick().len(), 6);
    assert!(Quality::Extreme.kbps(1920, 1080, 30) > Quality::VeryHigh.kbps(1920, 1080, 30));
}

#[test]
fn speed_preset_and_encode_fields_reach_ffmpeg_args() {
    let mut o =
        crate::core::export::catalog::draft_from_preset("youtube.high", "a", "a", true).unwrap();
    o.encode.preset = SpeedPreset::Slow;
    o.encode.tune = Tune::Film;
    o.encode.pixel_format = PixelFormat::Yuv444p;
    o.encode.profile = Profile::High444;
    let dir = std::env::temp_dir().join("rust-shot-args-test");
    let _ = std::fs::create_dir_all(&dir);
    let input = test_input(&dir);
    let mut set = ExportSet::default();
    set.outputs = vec![o];
    let plan = crate::core::export::resolve::resolve(&set, &input).unwrap();
    let args = plan.outputs[0].ffmpeg_args();
    assert!(args.contains(&"-preset".into()));
    assert!(args.contains(&"slow".into()));
    assert!(args.contains(&"-tune".into()));
    assert!(args.contains(&"film".into()));
    assert!(args.contains(&"yuv444p".into()));
    assert!(args.contains(&"-profile:v".into()));
    assert!(args.contains(&"high444".into()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lossless_forces_cpu_and_qp_zero() {
    let mut o =
        crate::core::export::catalog::draft_from_preset("youtube.high", "a", "a", true).unwrap();
    o.encode.encoder = Encoder::Gpu;
    o.encode.lossless = true;
    o.encode.rate = RateControl::Crf(0);
    let dir = std::env::temp_dir().join("rust-shot-lossless-test");
    let _ = std::fs::create_dir_all(&dir);
    let input = test_input(&dir);
    let mut set = ExportSet::default();
    set.outputs = vec![o];
    let plan = crate::core::export::resolve::resolve(&set, &input).unwrap();
    let p = &plan.outputs[0];
    assert_eq!(p.encoder, "libx264");
    let args = p.ffmpeg_args();
    assert!(args.contains(&"-qp".into()));
    let _ = std::fs::remove_dir_all(&dir);
}

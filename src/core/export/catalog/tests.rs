use super::*;

#[test]
fn catalog_shape() {
    assert_eq!(presets().len(), 32);
    let platforms: std::collections::BTreeSet<_> = presets().iter().map(|p| p.platform()).collect();
    assert_eq!(platforms.len(), 8);
    for p in presets() {
        assert!(p.width % 2 == 0 && p.height % 2 == 0, "{} odd size", p.id);
        assert!(p.video_kbps >= 1000, "{}", p.id);
    }
    assert!(preset("youtube.high").is_some());
    assert!(preset("nope.none").is_none());
}

#[test]
fn builtin_sets_match_the_approved_tables() {
    let all = builtin_templates();
    assert_eq!(all.len(), 4);
    let first = &all[0];
    assert_eq!(first.template, "Một lần quay · Ba tỷ lệ");
    assert_eq!(first.outputs.len(), 3);
    assert_eq!(first.outputs[0].preset, "youtube.high");
    assert_eq!(
        (first.outputs[0].width, first.outputs[0].height),
        (1920, 1080)
    );
    assert_eq!(first.outputs[1].fit, Fit::Blur);
    assert_eq!(first.outputs[1].encode.video_kbps, 9000);
    assert_eq!(
        (first.outputs[2].width, first.outputs[2].height),
        (1080, 1080)
    );
    assert_eq!(first.outputs[2].encode.video_kbps, 6000);

    let third = &all[2];
    assert_eq!(third.outputs.len(), 3);
    assert_eq!(third.outputs[0].encode.container, Container::Mkv);
    assert_eq!(third.outputs[1].encode.container, Container::Mp4);
    assert_eq!(third.outputs[2].encode.container, Container::Webm);
    assert_eq!(third.outputs[2].encode.codec, Codec::Vp9);
    assert_eq!(all[3].outputs.len(), 2);
    for set in all {
        let ids: std::collections::BTreeSet<_> = set.outputs.iter().map(|o| &o.id).collect();
        assert_eq!(
            ids.len(),
            set.outputs.len(),
            "duplicate ids in {}",
            set.template
        );
        assert!((1..=3).contains(&set.outputs.len()));
    }
}

#[test]
fn i18n_platform_and_template_labels_follow_language() {
    assert_eq!(platform_label("other", true), "Tuỳ chỉnh");
    assert_eq!(platform_label("other", false), "Custom");
    assert_eq!(
        template_label("Một lần quay · Ba tỷ lệ", true),
        "Một lần quay · Ba tỷ lệ"
    );
    assert_eq!(
        template_label("Một lần quay · Ba tỷ lệ", false),
        "One recording · Three ratios"
    );
    assert_eq!(template_label("Mine", false), "Mine");
    let vi = builtin_templates_localized(true);
    let en = builtin_templates_localized(false);
    assert_eq!(vi[0].outputs[2].name, "Vuông");
    assert_eq!(en[0].outputs[2].name, "Square");
    assert_eq!(en[0].template, "Một lần quay · Ba tỷ lệ");
    assert_eq!(en[2].outputs[0].name, "Archive");
    assert_eq!(
        template_label("Dọc và bảng tin", false),
        "Vertical and feed"
    );
    let draft = draft_from_preset("tiktok.high", "b", "tiktok", false).unwrap();
    assert_eq!(draft.name, "TikTok");
}

#[test]
fn drafts_from_presets_use_catalog_numbers() {
    let draft = draft_from_preset("tiktok.high", "b", "tiktok", true).unwrap();
    assert_eq!((draft.width, draft.height, draft.fps), (1080, 1920, 30));
    assert_eq!(draft.encode.video_kbps, 9000);
    assert_eq!(draft.name, "TikTok");
    assert_eq!(draft.level, "high");
    assert_eq!(ratio_label(1080, 1920), "9:16");
}

#[test]
fn platform_presets_follow_source_ratio_and_quality() {
    let yt = draft_from_preset("youtube.high", "a", "youtube", true).unwrap();
    assert!(yt.follow_source);
    assert!(yt.fps_source);
    assert_eq!(yt.ratio, "16:9");
    assert_eq!(yt.quality, Quality::High);
    let ig = draft_from_preset("instagram.medium", "b", "instagram", true).unwrap();
    assert_eq!(ig.ratio, "4:5");
    assert_eq!(ig.quality, Quality::Standard);
    let all = builtin_templates();
    for set in all {
        for out in &set.outputs {
            assert!(out.follow_source, "{} fixed frame", set.template);
            assert!(out.fps_source, "{} fixed fps", set.template);
        }
    }
    assert_eq!(all[0].outputs[0].ratio, "16:9");
    assert_eq!(all[0].outputs[1].ratio, "9:16");
    assert_eq!(all[0].outputs[2].ratio, "1:1");
}

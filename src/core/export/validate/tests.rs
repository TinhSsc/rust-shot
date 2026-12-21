use super::*;

fn draft(id: &str, suffix: &str) -> OutputDraft {
    OutputDraft {
        id: id.into(),
        name: "Out".into(),
        file: FileDraft {
            suffix: suffix.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn set(outputs: Vec<OutputDraft>) -> ExportSet {
    ExportSet {
        template: String::new(),
        mode: RunMode::Simultaneous,
        outputs,
    }
}

#[test]
fn counts_and_ids() {
    assert_eq!(validate(&set(vec![]))[0].code, IssueCode::NoOutputs);
    let four = set(vec![
        draft("a", "a"),
        draft("b", "b"),
        draft("c", "c"),
        draft("d", "d"),
    ]);
    assert!(validate(&four)
        .iter()
        .any(|i| i.code == IssueCode::TooManyOutputs));
    let mut off = draft("a", "a");
    off.enabled = false;
    assert!(validate(&set(vec![off]))
        .iter()
        .any(|i| i.code == IssueCode::NoEnabled));
    let dup = set(vec![draft("a", "one"), draft("A", "two")]);
    assert!(validate(&dup)
        .iter()
        .any(|i| i.code == IssueCode::DuplicateId));
    let suffix = set(vec![draft("a", "same"), draft("b", "SAME")]);
    assert!(validate(&suffix)
        .iter()
        .any(|i| i.code == IssueCode::DuplicateSuffix));
}

#[test]
fn encode_rules() {
    let mut a = draft("a", "a");
    a.encode.container = Container::Mp4;
    a.encode.codec = Codec::Vp9;
    assert!(validate(&set(vec![a]))
        .iter()
        .any(|i| i.code == IssueCode::CodecContainer));

    let mut b = draft("b", "b");
    b.follow_source = false;
    b.width = 1081;
    assert!(validate(&set(vec![b]))
        .iter()
        .any(|i| i.code == IssueCode::OddSize));

    let mut c = draft("c", "c");
    c.fps = 0;
    assert!(validate(&set(vec![c]))
        .iter()
        .any(|i| i.code == IssueCode::BadFps));

    let mut d = draft("d", "d");
    d.encode.rate = RateControl::Crf(60);
    assert!(validate(&set(vec![d]))
        .iter()
        .any(|i| i.code == IssueCode::BadCrf(60)));

    let mut e = draft("e", "e");
    e.audio.mode = AudioMode::Required;
    assert!(!validate(&set(vec![e]))
        .iter()
        .any(|i| i.code == IssueCode::AudioRequired));

    let mut f = draft("f", "f");
    f.encode.gop = 5000;
    assert!(validate(&set(vec![f]))
        .iter()
        .any(|i| i.code == IssueCode::BadGop));
}

#[test]
fn names_paths_and_templates() {
    for bad in ["a/b", "a\\b", "a:b", "a?b", "con", "LPT1", "trail.", "..x"] {
        let mut d = draft("a", bad);
        d.file.suffix = bad.into();
        assert!(
            validate(&set(vec![d]))
                .iter()
                .any(|i| i.code == IssueCode::BadSuffix),
            "{bad}"
        );
    }
    assert!(!invalid_component("tiktok-1"));
    assert!(reserved("CON.mp4"));
    assert!(!reserved("console"));

    let mut e = draft("e", "e");
    e.file.name = "{session}-{bogus}.{ext}".into();
    assert!(validate(&set(vec![e]))
        .iter()
        .any(|i| i.code == IssueCode::BadTemplateName));

    let mut g = draft("g", "g");
    g.file.dir = Some(std::path::PathBuf::from("C:/Users/..\\secret"));
    assert!(validate(&set(vec![g]))
        .iter()
        .any(|i| i.code == IssueCode::BadDir));
}

#[test]
fn alpha_requires_webm_vp9_and_missing_image_is_a_warning() {
    let mut a = draft("a", "a");
    a.encode.container = Container::Mp4;
    a.encode.codec = Codec::H264;
    a.composition = Some(super::Composition {
        layout: super::FrameLayout::Contain,
        background: super::Background::Transparent,
        ..Default::default()
    });
    let issues = validate(&set(vec![a]));
    assert!(issues
        .iter()
        .any(|i| i.code == IssueCode::AlphaUnsupported && i.is_error()));

    let mut b = draft("b", "b");
    b.composition = Some(super::Composition {
        layout: super::FrameLayout::Contain,
        background: super::Background::Image {
            path: "definitely-missing-bg.png".into(),
        },
        ..Default::default()
    });
    let set_b = set(vec![b]);
    let issue = background_file_issue(&set_b).unwrap();
    assert_eq!(issue.code, IssueCode::MissingBackgroundImage);
    assert!(!issue.is_error());
}

#[test]
fn source_checks_are_warnings_or_fps_errors() {
    let mut a = draft("a", "a");
    a.fps_source = false;
    a.fps = 60;
    let mut b = draft("b", "b");
    b.follow_source = false;
    b.width = 3840;
    b.height = 2160;
    let issues = validate_source(&set(vec![a, b]), (1920, 1080), 30);
    assert!(issues
        .iter()
        .any(|i| i.code == IssueCode::FpsAboveSource(30)));
    let up = issues
        .iter()
        .find(|i| i.code == IssueCode::Upscale)
        .unwrap();
    assert!(!up.is_error());
    assert_eq!(errors(&issues), 1);
}

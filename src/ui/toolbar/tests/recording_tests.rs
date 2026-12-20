use super::*;

#[test]
fn persistent_record_controls() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for i in 0..12 {
        s.status = Some(ctl.snapshot());
        s.folded = i % 4 < 2;
        assert_eq!(s.target_width(), if s.folded { 242. } else { 434. });
        assert!(matches!(click(&ctx, &mut s, 111.), Some(Command::Toggle)));
        assert!(matches!(click(&ctx, &mut s, 147.), Some(Command::Stop)));
        ctl.toggle();
    }
}

#[test]
fn recording_utilities_keep_nav_width_with_wide_panels() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State {
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    for (x, panel, width) in [
        (267., Panel::Audio, 434.),
        (303., Panel::FolderMenu, 434.),
        (339., Panel::Settings, 434.),
    ] {
        click(&ctx, &mut s, x);
        assert_eq!(s.panel, panel);
        assert_eq!(s.target_width(), width);
    }
}

#[test]
fn actual_frames_keep_stop_fixed_through_reversal() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State {
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    s.prefs.reduce_motion = false;
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    let mut previous = 434_f32;
    for frame in 0..80 {
        s.folded = (4..12).contains(&frame) || (34..56).contains(&frame);
        if frame == 7 || frame == 42 {
            ctl.toggle();
            s.status = Some(ctl.snapshot());
        }
        let mut width = 0.;
        let out = ctx.run(
            RawInput {
                time: Some(frame as f64 / 60.),
                screen_rect: Some(rect(0., 0., 800., 500.)),
                ..Default::default()
            },
            |ctx| {
                width = s.dimensions(ctx, 800.).0;
                render(&mut s, ctx, rect(0., 0., width, HEIGHT), None);
            },
        );
        assert!((242. ..=434.).contains(&width));
        assert!(
            (previous - width).abs() <= 23.,
            "frame {frame}: {previous} -> {width}"
        );
        if frame == 52 {
            assert_eq!(width, 242.);
        }
        assert!(
            out.shapes
                .iter()
                .any(|sh| matches!(&sh.shape,Shape::Rect(rc) if rc.rect==rect(131.,8.,32.,32.))),
            "stop disappeared in frame {frame}"
        );
        previous = width;
    }
    assert_eq!(previous, 434.);
}

#[test]
fn only_one_control_row_is_painted_on_every_recording_transition() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    for f in 0..90 {
        let live = matches!(f,10..=39|45..=47|50..=61);
        let saving = matches!(f,30..=39|59..=61);
        s.status = live.then_some(Snapshot {
            elapsed: std::time::Duration::from_secs(84),
            paused: false,
            stopped: saving,
        });
        let out = ctx.run(
            RawInput {
                time: Some(f as f64 / 60.),
                screen_rect: Some(rect(0., 0., 800., 200.)),
                ..Default::default()
            },
            |ctx| {
                let w = s.dimensions(ctx, 800.).0;
                render(&mut s, ctx, rect(0., 0., w, HEIGHT), None);
            },
        );
        let labels = texts(&out);
        assert_eq!(
            labels.iter().any(|x| x == "Ảnh" || x == "Video"),
            !live,
            "frame {f}"
        );
        assert_eq!(
            labels.iter().any(|x| x == "01:24"),
            live && !saving,
            "frame {f}"
        );
        assert_eq!(labels.iter().any(|x| x == "Đang lưu"), saving, "frame {f}");
    }
}

#[test]
fn close_is_separate_from_fold_and_confirmed_before_stopping() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for narrow in [false, true] {
        s.narrow = narrow;
        for mode in [Mode::Photo, Mode::Video] {
            s.mode = mode;
            s.folded = false;
            let width = s.target_width();
            assert!(matches!(
                click(&ctx, &mut s, width - 23.),
                Some(Command::Close)
            ));
            click(&ctx, &mut s, width - 59.);
            assert!(s.folded);
            assert!(matches!(click(&ctx, &mut s, 137.), Some(Command::Close)));
        }
    }
    for paused in [false, true] {
        s.status = Some(Snapshot {
            elapsed: std::time::Duration::from_secs(4),
            paused,
            stopped: false,
        });
        s.folded = paused;
        let x = s.target_width() - 23.;
        assert!(matches!(click(&ctx, &mut s, x), Some(Command::Close)));
        assert_eq!(s.panel, Panel::None);
        s.prefs.on_close = crate::settings::preferences::CloseAction::Quit;
        assert!(matches!(click(&ctx, &mut s, x), Some(Command::Close)));
        s.prefs.on_close = crate::settings::preferences::CloseAction::Hide;
    }
}

#[test]
fn multi_export_keeps_recording_controls_fixed() {
    let mut s = State::default();
    let set = crate::core::export::catalog::builtin_template(0).unwrap();
    s.prefs.export.applied = Some(set);
    s.folded = false;

    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    s.status = Some(ctl.snapshot());

    assert_eq!(s.target_width(), 434.);
    s.folded = true;
    assert_eq!(s.target_width(), 242.);
    s.status = None;
    s.folded = false;
    assert_eq!(s.target_width(), 442.);
}

#[test]
fn failed_video_preserves_tools_and_offers_recovery() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        failed_video: Some("failed.mp4".into()),
        mode: Mode::Video,
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    assert_eq!(s.target_width(), 434.);
    assert!(texts(&frame(&ctx, &mut s, vec![]).0)
        .iter()
        .any(|v| v == "Lỗi lưu"));
    assert!(matches!(
        click(&ctx, &mut s, 145.),
        Some(Command::RecoverVideo)
    ));
    assert!(matches!(click(&ctx, &mut s, 195.), Some(Command::Snapshot)));
    s.recovering = true;
    assert!(click(&ctx, &mut s, 145.).is_none());
}

#[test]
fn partial_failure_only_retries_the_failed_destination() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    let mut n = notice("Ảnh đã lưu", "Clipboard", true);
    n.image = Some(Arc::new(image::RgbaImage::new(1, 1)));
    n.copy_failed = true;
    s.notices.push(n);
    let pos = pos2(400., 97.);
    assert!(matches!(
        click_at(&ctx, &mut s, pos),
        Some(Command::CopyImage(_))
    ));
    let n = s.notices.last_mut().unwrap();
    n.copy_failed = false;
    n.save_failed = true;
    assert!(matches!(
        click_at(&ctx, &mut s, pos),
        Some(Command::SaveAs(_))
    ));
}

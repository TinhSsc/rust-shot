use super::*;

#[test]
fn closing_panel_on_recording_transition_fades_then_discards_geometry() {
    let ctx = Context::default();
    setup(&ctx);
    let mut state = State {
        panel: Panel::Scope,
        mode: Mode::Video,
        ..Default::default()
    };
    state.prefs.reduce_motion = false;
    state.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    state.prefs.effects.menus = true;
    let mut step = |state: &mut State, t: f64| {
        let mut size = (0_f32, 0_f32);
        ctx.run(
            RawInput {
                time: Some(t),
                screen_rect: Some(rect(0., 0., 850., 480.)),
                ..Default::default()
            },
            |ctx| size = state.dimensions(ctx, 850.),
        );
        size
    };
    let mut t = 0.;
    for _ in 0..30 {
        t += 0.016;
        step(&mut state, t);
    }
    let (opened_w, opened_h) = step(&mut state, t);
    assert_eq!(opened_w, 538.);
    assert!(opened_h > 0., "panel phai dang mo, h {opened_h}");
    state.panel = Panel::None;
    state.status = Some(Snapshot {
        elapsed: std::time::Duration::from_secs(1),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    // Frame retarget đầu trả đúng vị trí cũ (liên tục); frame kế phải đang
    // giữa tween — chứng minh không nhảy thẳng đích.
    t += 0.016;
    let _ = step(&mut state, t);
    t += 0.016;
    let (first_w, _) = step(&mut state, t);
    let target = state.target_width();
    assert!(
        first_w > target && first_w < opened_w,
        "first {first_w} phai giua {opened_w} va {target}"
    );
    // Sau khi tween chạy hết: geometry cũ bị bỏ, cửa sổ về (target, 0).
    for _ in 0..40 {
        t += 0.016;
        step(&mut state, t);
    }
    let (w, h) = step(&mut state, t);
    assert_eq!(w, target.round());
    assert_eq!(h, 0.);
}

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
        let folded = i % 4 < 2;
        s.folded = folded;
        if folded {
            assert_eq!(s.target_width(), crate::core::layout::CLOSE_SLOT + 48.);
            assert!(click(&ctx, &mut s, 24.).is_none());
            assert!(!s.folded, "round button expands the bar");
            s.folded = true;
        } else {
            assert_eq!(s.target_width(), 434.);
            assert!(matches!(click(&ctx, &mut s, 203.), Some(Command::Toggle)));
            assert!(matches!(click(&ctx, &mut s, 272.), Some(Command::Stop)));
            ctl.toggle();
        }
    }
}

#[test]
fn recording_audio_toggles_keep_nav_width_and_saved_preferences() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State {
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    let saved = (s.prefs.video.mic, s.prefs.video.system_audio);
    for x in [112., 145.] {
        click(&ctx, &mut s, x);
        assert_eq!(s.panel, Panel::None);
        assert_eq!(s.target_width(), 434.);
    }
    assert_eq!(s.session_mic, Some(!saved.0));
    assert_eq!(s.session_system, Some(!saved.1));
    assert_eq!((s.prefs.video.mic, s.prefs.video.system_audio), saved);
}

#[test]
fn actual_frames_show_stop_in_both_layouts_through_reversal() {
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
        let folded = (4..12).contains(&frame) || (34..56).contains(&frame);
        s.folded = folded;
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
        assert!((84. ..=434.).contains(&width));
        assert!(
            (previous - width).abs() <= 85.,
            "frame {frame}: {previous} -> {width}"
        );
        if frame == 52 {
            assert_eq!(width, 84.);
        }
        if folded {
            assert!(
                out.shapes.iter().any(
                    |sh| matches!(&sh.shape, Shape::Circle(c) if (c.radius - 20.).abs() < 0.5)
                ),
                "round button missing in frame {frame}"
            );
        } else {
            assert!(
                out.shapes
                    .iter()
                    .any(|sh| matches!(&sh.shape,Shape::Rect(rc) if rc.rect==if width>=432. {rect(246.,8.,52.,32.)}else{rect(131.,8.,32.,32.)})),
                "stop disappeared in frame {frame}"
            );
        }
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
            stage: Default::default(),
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
            let close_x = s.target_width() - 23.;
            assert!(matches!(click(&ctx, &mut s, close_x), Some(Command::Close)));
        }
    }
    for paused in [false, true] {
        s.status = Some(Snapshot {
            elapsed: std::time::Duration::from_secs(4),
            paused,
            stopped: false,
            stage: Default::default(),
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
    assert_eq!(s.target_width(), 84.);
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

#[test]
fn recording_timer_keeps_fixed_text_size_past_100_minutes() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        status: Some(Snapshot {
            elapsed: std::time::Duration::from_secs(84),
            paused: false,
            stopped: false,
            stage: Default::default(),
        }),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::Vi;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let short = text_rect(&out, "01:24");
    s.status = Some(Snapshot {
        elapsed: std::time::Duration::from_secs(6000),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let long = text_rect(&out, "100:00");
    assert!(
        (short.height() - long.height()).abs() < 0.5,
        "font size must stay fixed: {:?} vs {:?}",
        short,
        long
    );
    assert!(
        (short.center().x - long.center().x).abs() < 0.5,
        "timer center must stay fixed: {:?} vs {:?}",
        short,
        long
    );
}

#[test]
fn recording_pulse_stops_when_paused() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        ..Default::default()
    };
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.prefs.effects.pulse = true;
    let red = theme::palette(false).danger;
    let render_at = |s: &mut State, time: f64| -> FullOutput {
        ctx.run(
            RawInput {
                time: Some(time),
                screen_rect: Some(rect(0., 0., 850., 480.)),
                ..Default::default()
            },
            |ctx| {
                let (w, h) = s.dimensions(ctx, 850.);
                render(
                    s,
                    ctx,
                    rect(0., 0., w, HEIGHT),
                    (h > 0.).then(|| rect(0., 60., s.panel_width(), h)),
                );
            },
        )
    };
    let circle_fill = |out: &FullOutput| -> Option<Color32> {
        out.shapes.iter().find_map(|sh| match &sh.shape {
            Shape::Circle(c) if (c.radius - 6.).abs() < 0.1 => Some(c.fill),
            _ => None,
        })
    };
    s.status = Some(Snapshot {
        elapsed: std::time::Duration::from_secs(4),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    let out = render_at(&mut s, 1.0);
    let fill = circle_fill(&out).expect("active REC dot");
    assert_ne!(fill, red, "pulse should brighten the dot at mid-cycle");
    s.status = Some(Snapshot {
        elapsed: std::time::Duration::from_secs(4),
        paused: true,
        stopped: false,
        stage: Default::default(),
    });
    let out = render_at(&mut s, 1.0);
    assert!(
        circle_fill(&out).is_none(),
        "paused state must not draw pulsing REC dot"
    );
}

#[test]
fn exporting_stage_shows_exporting_label_instead_of_saving() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    ctl.mark_ready();
    ctl.stop();
    ctl.mark_exporting();
    let mut s = State {
        mode: Mode::Video,
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    assert_eq!(s.phase(), Phase::Exporting);
    let out = ctx.run(
        RawInput {
            time: Some(0.1),
            screen_rect: Some(rect(0., 0., 800., 200.)),
            ..Default::default()
        },
        |ctx| {
            let w = s.dimensions(ctx, 800.).0;
            render(&mut s, ctx, rect(0., 0., w, HEIGHT), None);
        },
    );
    let labels = texts(&out);
    assert!(labels.iter().any(|x| x == "Đang xuất"), "{labels:?}");
    assert!(!labels.iter().any(|x| x == "Đang lưu"), "{labels:?}");
}

#[test]
fn recording_and_idle_actions_keep_distinct_labels_without_overlap() {
    for lang in [crate::i18n::Language::Vi, crate::i18n::Language::En] {
        let ctx = Context::default();
        setup(&ctx);
        let t = *lang.text();
        let ctl = crate::core::clock::Control::default();
        ctl.begin();
        ctl.mark_ready();
        let mut s = State {
            mode: Mode::Video,
            status: Some(ctl.snapshot()),
            ..Default::default()
        };
        s.prefs.lang = lang;
        s.prefs.reduce_motion = true;
        let (out, _) = frame(&ctx, &mut s, vec![]);
        let pause = text_rect(&out, t.pause);
        let stop = text_rect(&out, t.flow_stop);
        assert!(!pause.intersects(stop), "{lang:?}: {pause:?} {stop:?}");
        assert!(pause.right() <= stop.left());
        assert!(stop.right() <= 850.);
    }
}

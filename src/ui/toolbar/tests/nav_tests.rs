use super::*;

#[test]
fn tabs_preserve_region_and_panel() {
    let ctx = Context::default();
    setup(&ctx);
    let r = Region::between((0, 0), (340, 250));
    let mut s = State {
        selection: r,
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    click(&ctx, &mut s, 140.);
    assert!(s.mode == Mode::Video);
    click(&ctx, &mut s, 408.);
    assert_eq!(s.panel, Panel::FolderMenu);
    click(&ctx, &mut s, 54.);
    assert!(s.mode == Mode::Photo);
    assert_eq!(s.panel, Panel::FolderMenu);
    click(&ctx, &mut s, 348.);
    assert_eq!(s.panel, Panel::Settings);
    assert_eq!(s.selection, r);
}

#[test]
fn switching_mode_closes_scope_menu_and_restores_each_mode_selection() {
    let ctx = Context::default();
    setup(&ctx);
    let photo = Region::between((10, 10), (210, 210)).unwrap();
    let video = Region::between((300, 300), (500, 500)).unwrap();
    let mut s = State {
        mode: Mode::Photo,
        selection: Some(photo),
        photo_draft: Some(photo),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    s.sources
        .add(crate::core::source::SourceKind::Region, video, None);
    s.panel = Panel::Scope;
    s.scope_sub = Some(ScopeKind::Window);
    s.scope_kind = ScopeKind::Screen;
    click(&ctx, &mut s, 140.);
    assert_eq!(s.mode, Mode::Video);
    assert_eq!(s.panel, Panel::None);
    assert_eq!(s.scope_sub, None);
    assert_eq!(s.scope_kind, ScopeKind::Region);
    assert_eq!(s.selection, Some(video));
    assert_eq!(s.photo_draft, Some(photo));
    s.panel = Panel::Scope;
    s.scope_sub = Some(ScopeKind::Monitor);
    click(&ctx, &mut s, 54.);
    assert_eq!(s.mode, Mode::Photo);
    assert_eq!(s.panel, Panel::None);
    assert_eq!(s.scope_sub, None);
    assert_eq!(s.scope_kind, ScopeKind::Screen);
    assert_eq!(s.selection, Some(photo));
    assert_eq!(s.sources.selected().map(|s| s.area), Some(video));
}

#[test]
fn switching_mode_restores_each_mode_scope_choice() {
    let ctx = Context::default();
    setup(&ctx);
    let recent = Region::between((10, 10), (310, 210)).unwrap();
    let mut s = State {
        mode: Mode::Photo,
        ..Default::default()
    };
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.prefs.area = Some(recent);
    s.panel(Panel::Scope);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let cmd = click_at(&ctx, &mut s, text_rect(&out, "Toàn màn hình").center());
    assert!(matches!(cmd, Some(Command::Select(_))));
    assert_eq!(s.scope_kind, ScopeKind::Screen);
    click(&ctx, &mut s, 140.);
    assert_eq!(s.mode, Mode::Video);
    assert_eq!(s.scope_kind, ScopeKind::Region);
    s.panel(Panel::Scope);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let cmd = click_at(&ctx, &mut s, text_rect(&out, "Vùng gần nhất").center());
    assert!(matches!(cmd, Some(Command::Select(r)) if r == recent));
    assert_eq!(s.scope_kind, ScopeKind::Recent);
    click(&ctx, &mut s, 54.);
    assert_eq!(s.mode, Mode::Photo);
    assert_eq!(s.scope_kind, ScopeKind::Screen);
    click(&ctx, &mut s, 140.);
    assert_eq!(s.mode, Mode::Video);
    assert_eq!(s.scope_kind, ScopeKind::Recent);
}

#[test]
fn moving_nav_snaps_width_instead_of_tweening() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        selecting: false,
        ..Default::default()
    };
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    let width = |s: &mut State, time: f64| {
        let mut w = 0.;
        let _ = ctx.run(
            RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(850., 480.))),
                ..Default::default()
            },
            |ctx| {
                w = s.dimensions(ctx, 850.).0;
            },
        );
        w
    };
    assert!((width(&mut s, 0.) - 538.).abs() < 0.1);
    s.moving_nav = true;
    s.mode = Mode::Photo;
    let snapped = width(&mut s, 0.01);
    assert!(
        (snapped - 442.).abs() < 0.1,
        "moving nav must snap width, got {snapped}"
    );
}

#[test]
fn settings_button_keeps_behavior_when_update_arrow_is_visible() {
    use crate::core::update::{UpdateStatus, UpdateUi, Version4};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.update = UpdateUi {
        status: UpdateStatus::Available(Version4::parse("0.3.0.5").unwrap()),
        ..Default::default()
    };
    let (_, cmd) = frame(&ctx, &mut s, vec![]);
    assert!(cmd.is_none());
    let cmd = click(&ctx, &mut s, 348.);
    assert!(cmd.is_none());
    assert_eq!(s.panel, Panel::Settings);
}

#[test]
fn folded_idle_camera_video_chevron() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for x in [25., 61., 101.] {
        s.folded = true;
        assert_eq!(s.target_width(), 160.);
        click(&ctx, &mut s, x);
        assert!(!s.folded);
        if x == 61. {
            assert!(s.mode == Mode::Video);
        }
    }
}

#[test]
fn single_row() {
    for lang in [Language::Vi, Language::En] {
        for dpi in [1., 1.25, 1.5] {
            let ctx = Context::default();
            ctx.set_pixels_per_point(dpi);
            setup(&ctx);
            let mut s = State::default();
            s.prefs.lang = lang;
            s.prefs.reduce_motion = true;
            for rec in [false, true] {
                s.status = rec.then(|| crate::core::clock::Control::default().snapshot());
                for mode in [Mode::Photo, Mode::Video] {
                    s.mode = mode;
                    for selection in [None, Region::between((0, 0), (900, 800))] {
                        s.selection = selection;
                        for folded in [false, true] {
                            s.folded = folded;
                            let (out, _) = frame(&ctx, &mut s, vec![]);
                            for shape in out.shapes {
                                if let Shape::Text(text) = shape.shape {
                                    assert_eq!(text.galley.rows.len(), 1);
                                    assert!(
                                        (text.visual_bounding_rect().center().y - HEIGHT / 2.)
                                            .abs()
                                            < 5.
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn stable_width_across_photo_and_video() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for mode in [Mode::Photo, Mode::Video] {
        s.mode = mode;
        s.selection = None;
        assert!(click(&ctx, &mut s, 331.).is_none());
        s.selection = Region::between((0, 0), (340, 250));
        let video = mode == Mode::Video;
        if video {
            assert!(matches!(click(&ctx, &mut s, 331.), Some(Command::Start)));
        } else {
            assert!(!texts(&frame(&ctx, &mut s, vec![]).0)
                .iter()
                .any(|x| x == "Chụp"));
        }
        s.countdown = Some(3);
        let out = frame(&ctx, &mut s, vec![]).0;
        assert!(texts(&out).contains(&"00:03".to_string()));
        assert!(matches!(
            click(&ctx, &mut s, if video { 331. } else { 241. }),
            Some(Command::Cancel)
        ));
        assert_eq!(
            s.target_width(),
            if s.mode == Mode::Video { 538. } else { 442. }
        );
        s.countdown = None;
        s.processing = true;
        assert_eq!(s.can_start(), mode == Mode::Video);
        assert_eq!(
            s.target_width(),
            if s.mode == Mode::Video { 538. } else { 442. }
        );
        s.processing = false;
    }
    s.narrow = true;
    assert_eq!(s.target_width(), 396.);
    click(&ctx, &mut s, 300.);
    assert_eq!(s.panel, Panel::More);
}

#[test]
fn reverse_without_jump() {
    let a = Tween {
        from: 558.,
        to: 234.,
        start: 0.,
    };
    let halfway = a.sample(0.11);
    let expected = 558. + (234. - 558.) * 0.875;
    assert!((halfway - expected).abs() < 0.5);
    let b = Tween {
        from: halfway,
        to: 558.,
        start: 0.11,
    };
    assert_eq!(b.sample(0.11), halfway);
    assert!(b.sample(0.24) > halfway);
    assert_eq!(b.sample(0.4), 558.);
}

#[test]
fn keyboard_tab_focuses_buttons() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    let tab = |pressed| Event::Key {
        key: Key::Tab,
        physical_key: Some(Key::Tab),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for _ in 0..4 {
        frame(&ctx, &mut s, vec![tab(true)]);
        frame(&ctx, &mut s, vec![tab(false)]);
    }
    assert!(ctx.memory(|m| m.focused()).is_some());
}

#[test]
fn labelled_tab_has_active_background_only_while_selecting() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        selecting: true,
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    let bg = theme::palette(false).tab_active;
    let has_bg = |out: &FullOutput, x: f32| {
        out.shapes.iter().any(|sh| {
            matches!(&sh.shape, Shape::Rect(rc)
                if rc.fill == bg && rc.rect.contains(pos2(x, HEIGHT / 2.)))
        })
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(has_bg(&out, 20.), "photo tab carries the active wash");
    assert!(
        !has_bg(&out, 140.),
        "video tab has no wash while photo is active"
    );
    s.mode = Mode::Video;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(has_bg(&out, 140.), "video tab carries the active wash");
    assert!(!has_bg(&out, 20.), "photo tab loses the wash");
    s.selecting = false;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(!has_bg(&out, 20.), "idle photo tab loses the wash");
    assert!(!has_bg(&out, 140.), "idle video tab loses the wash");
    let text = theme::palette(false).text;
    assert!(out
        .shapes
        .iter()
        .any(|sh| matches!(&sh.shape, Shape::Text(t)
        if t.galley.text().contains("Video") && t.fallback_color == text)));
}

fn frame_at(
    ctx: &Context,
    state: &mut State,
    time: f64,
    events: Vec<Event>,
) -> (FullOutput, Option<Command>) {
    let mut action = None;
    let out = ctx.run(
        RawInput {
            time: Some(time),
            screen_rect: Some(rect(0., 0., 850., 480.)),
            events,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = state.dimensions(ctx, 850.);
            action = render(
                state,
                ctx,
                rect(0., 0., w, HEIGHT),
                (h > 0.).then(|| rect(0., 60., state.panel_width(), h)),
            );
        },
    );
    (out, action)
}

#[test]
fn tab_pill_slides_continuously_between_modes() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        selecting: true,
        ..Default::default()
    };
    s.prefs.reduce_motion = false;
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.effects.nav = true;
    s.prefs.effects.buttons = true;
    let bg = theme::palette(false).tab_active;
    let pill_center = |out: &FullOutput| -> Option<f32> {
        out.shapes.iter().find_map(|sh| match &sh.shape {
            Shape::Rect(rc) if rc.fill == bg && rc.rect.width() > 60. => Some(rc.rect.center().x),
            _ => None,
        })
    };
    let mut t = 0.;
    let mut photo_x = 0.;
    for _ in 0..30 {
        let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
        photo_x = pill_center(&out).expect("photo pill");
        t += 1. / 60.;
    }
    s.mode = Mode::Video;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    let first = pill_center(&out).expect("moving pill");
    assert!(
        (first - photo_x).abs() < 1.,
        "pill should start from current position: {photo_x} -> {first}"
    );
    t += 0.05;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    let mid = pill_center(&out).expect("mid pill");
    assert!(
        mid > photo_x + 4. && mid < 140. - 4.,
        "pill should be between tabs mid-transition: {photo_x} -> {mid}"
    );
    // Bấm lại chế độ hiện tại không được khởi động lại animation.
    s.mode = Mode::Video;
    t += 1. / 60.;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    let next = pill_center(&out).expect("next pill");
    assert!(
        next >= mid - 0.5,
        "re-selecting current mode must not restart slide: {mid} -> {next}"
    );
    t += 0.3;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    let end = pill_center(&out).expect("video pill");
    assert!((end - 140.).abs() < 1.5, "pill settles on video: {end}");
}

#[test]
fn rapid_tab_switches_keep_the_action_and_tabs_in_place() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        selection: Region::between((0, 0), (600, 400)),
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = false;
    for i in 0..20 {
        s.mode = if i % 2 == 0 { Mode::Photo } else { Mode::Video };
        let out = frame(&ctx, &mut s, vec![]).0;
        assert_eq!(s.target_width(), if i % 2 == 0 { 442. } else { MAX_WIDTH });
        for (label, x) in [("Ảnh", 65.), ("Video", 151.)] {
            assert!(
                (text_rect(&out, label).center().x - x).abs() < 2.,
                "frame {i}, {label}"
            );
        }
    }
}

#[test]
fn fractional_device_width_keeps_record_action() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        selection: Region::between((0, 0), (400, 300)),
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    for narrow in [false, true] {
        s.narrow = narrow;
        for scale in [1.1_f32, 1.25, 1.4, 1.5, 1.75] {
            let w = (s.target_width() * scale).round() / scale;
            let out = ctx.run(
                RawInput {
                    screen_rect: Some(rect(0., 0., 600., 180.)),
                    ..Default::default()
                },
                |ctx| {
                    render(&mut s, ctx, rect(0., 0., w, HEIGHT), None);
                },
            );
            assert!(
                texts(&out).iter().any(|t| t == "Quay"),
                "scale {scale}, width {w}"
            );
        }
    }
}

#[test]
fn narrow_display_keeps_record_cancel_and_window_controls() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        narrow: true,
        mode: Mode::Video,
        selection: Region::between((0, 0), (200, 200)),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    let press = |s: &mut State, x: f32| {
        let pos = pos2(x, 24.);
        let mut command = None;
        for pressed in [None, Some(true), Some(false)] {
            let mut events = vec![Event::PointerMoved(pos)];
            if let Some(pressed) = pressed {
                events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(rect(0., 0., 350., 100.)),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    let width = s.dimensions(ctx, 350.).0;
                    command = render(s, ctx, rect(0., 0., width, HEIGHT), None);
                },
            );
        }
        command
    };
    assert!(matches!(press(&mut s, 204.), Some(Command::Start)));
    s.countdown = Some(3);
    assert!(matches!(press(&mut s, 204.), Some(Command::Cancel)));
    s.countdown = None;
    assert!(matches!(press(&mut s, 327.), Some(Command::Close)));
    press(&mut s, 291.);
    assert!(s.folded);
}

#[test]
fn nav_drag_keeps_the_stack_without_triggering_actions() {
    let ctx = Context::default();
    setup(&ctx);
    for panel in [
        Panel::Scope,
        Panel::Settings,
        Panel::More,
        Panel::Quit,
        Panel::StopAndHide,
        Panel::Folders,
        Panel::Audio,
        Panel::FolderMenu,
    ] {
        let mut s = State {
            panel,
            scope_sub: Some(ScopeKind::Window),
            confirm: Some("example.png".into()),
            selection: Region::between((40, 30), (600, 500)),
            ..Default::default()
        };
        let original = s.selection;
        let pos = pos2(190., 24.);
        let press = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut s, vec![]);
        frame(&ctx, &mut s, vec![Event::PointerMoved(pos)]);
        frame(&ctx, &mut s, vec![press]);
        assert!(!s.moving_nav && s.panel == panel);
        let (_, cmd) = frame(&ctx, &mut s, vec![Event::PointerMoved(pos + vec2(0., 30.))]);
        assert!(s.moving_nav && cmd.is_none());
        let expected = if panel == Panel::Settings {
            Panel::None
        } else {
            panel
        };
        assert_eq!(s.panel, expected);
        assert_eq!(s.scope_sub, Some(ScopeKind::Window));
        assert_eq!(
            s.confirm.as_deref(),
            Some(std::path::Path::new("example.png"))
        );
        assert_eq!(s.selection, original);
        let dimensions = s.dimensions(&ctx, 850.);
        assert!(dimensions.0 > 0.);
        assert!(panel == Panel::Settings || dimensions.1 > 0.);
        frame(
            &ctx,
            &mut s,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

#[test]
fn nav_drag_start_closes_settings_panel() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Settings,
        ..Default::default()
    };
    let pos = pos2(190., 24.);
    frame(&ctx, &mut s, vec![]);
    frame(&ctx, &mut s, vec![Event::PointerMoved(pos)]);
    frame(
        &ctx,
        &mut s,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(s.panel, Panel::Settings);
    frame(&ctx, &mut s, vec![Event::PointerMoved(pos + vec2(0., 30.))]);
    assert!(s.moving_nav);
    assert_eq!(s.panel, Panel::None);
}

#[test]
fn photo_grace_period_does_not_relight_red_capture_button() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Photo,
        selection: Region::between((10, 10), (210, 210)),
        processing: true,
        processing_since: Some(std::time::Instant::now() + std::time::Duration::from_secs(1)),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    assert!(!s.photo_loading(std::time::Instant::now()));
    let p = theme::palette(false);
    let has_fill = |out: &FullOutput, color: Color32| {
        out.shapes.iter().any(|sh| {
            matches!(&sh.shape, Shape::Rect(rc)
                if rc.fill == color && rc.rect.contains(pos2(241., HEIGHT / 2.)))
        })
    };
    let (grace, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        has_fill(&grace, p.tab_active),
        "grace period still renders the action button"
    );
    assert!(
        !has_fill(&grace, p.danger),
        "grace period after a capture keeps the button neutral"
    );

    s.processing = false;
    s.processing_since = None;
    let (idle, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        !has_fill(&idle, p.danger),
        "idle photo button has no red wash"
    );
}

#[test]
fn notice_card_keeps_nav_width_and_panel_inside() {
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    assert_eq!(s.target_width(), 442.);
    s.notices.push(notice("Đã lưu và sao chép", "", false));
    let width = s.target_width();
    assert_eq!(width, 442.);
    let panel = s.panel_width();
    assert!(panel > width);
    let anchor = s.panel_anchor(width);
    assert!(anchor >= 0.);
    assert!(anchor <= width);
    s.notices.clear();
    assert_eq!(s.target_width(), 442.);
}

#[test]
fn settings_panel_keeps_nav_width_without_left_overhang() {
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.panel = Panel::Settings;
    assert_eq!(s.target_width(), 442.);
    let width = s.target_width();
    let anchor = s.panel_anchor(width);
    assert!(anchor >= 0.);
    assert!(anchor <= width);
}

#[test]
fn large_export_anchor_keeps_panel_from_shifting_nav() {
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.export.view = ExportView::Editor;
    s.export.large = true;
    assert_eq!(s.target_width(), 442.);
    let width = s.target_width();
    let panel = s.panel_width();
    assert!(panel > width);
    let anchor = s.panel_anchor(width);
    assert!(anchor >= 0.);
    assert!(anchor <= width);
}

#[test]
fn video_mode_has_audio_button_before_recording_photo_does_not() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        selecting: true,
        selection: Region::between((0, 0), (340, 250)),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    let original = s.prefs.video.mic;
    let cmd = click(&ctx, &mut s, 241.);
    assert!(cmd.is_none());
    assert_eq!(s.session_mic, Some(!original));
    assert_eq!(s.prefs.video.mic, original);
    click(&ctx, &mut s, 155.);
    assert_eq!(s.panel, Panel::Settings);
    assert_eq!(s.group, 2);
    s.panel = Panel::None;
    s.mode = Mode::Photo;
    click(&ctx, &mut s, 372.);
    assert_eq!(s.panel, Panel::None);
}

#[test]
fn audio_panel_is_quick_controls_and_links_to_settings() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        panel: Panel::Audio,
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::Vi;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Micrô"), "{all:?}");
    assert!(all.iter().any(|t| t == "Âm thanh máy tính"), "{all:?}");
    assert!(all.iter().any(|t| t == "Cài đặt âm thanh"), "{all:?}");
    assert!(!all.iter().any(|t| t == "Thiết bị"), "{all:?}");
    assert!(!all.iter().any(|t| t == "Tách track âm thanh"), "{all:?}");
    let link = text_rect(&out, "Cài đặt âm thanh").center();
    click_at(&ctx, &mut s, link);
    assert_eq!(s.panel, Panel::Settings);
    assert_eq!(s.group, 2);
}

#[test]
fn narrow_video_countdown_uses_single_record_button_and_cancels() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Video,
        narrow: true,
        selection: Region::between((0, 0), (400, 300)),
        countdown: Some(3),
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::Vi;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).contains(&"00:03".to_string()));
    let pos = text_rect(&out, "00:03").center();
    assert!(matches!(click_at(&ctx, &mut s, pos), Some(Command::Cancel)));
}

#[test]
fn closing_settings_panel_keeps_surface_until_fade_ends() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Settings,
        selecting: false,
        ..Default::default()
    };
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.prefs.effects.menus = true;
    let big_surface = |out: &FullOutput| {
        out.shapes
            .iter()
            .filter(|sh| {
                matches!(&sh.shape, Shape::Rect(rc)
                    if rc.rect.height() > 150.
                        && rc.rect.width() > 200.
                        && rc.fill.a() > 0)
            })
            .count()
    };
    let mut t = 0.;
    for _ in 0..16 {
        frame_at(&ctx, &mut s, t, vec![]);
        t += 1. / 60.;
    }
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    assert_eq!(big_surface(&out), 1);
    s.panel = Panel::None;
    t += 0.01;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    assert_eq!(
        big_surface(&out),
        1,
        "closing frame must replay cached panel"
    );
    t += crate::ui::toolbar::motion::BASE as f64 + 0.05;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    assert_eq!(big_surface(&out), 0, "panel surface gone after fade");
}

#[test]
fn switching_panel_while_open_keeps_one_surface() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Settings,
        selecting: false,
        ..Default::default()
    };
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.prefs.effects.menus = true;
    let big_surface = |out: &FullOutput| {
        out.shapes
            .iter()
            .filter(|sh| {
                matches!(&sh.shape, Shape::Rect(rc)
                    if rc.rect.height() > 150.
                        && rc.rect.width() > 200.
                        && rc.fill.a() > 0)
            })
            .count()
    };
    let mut t = 0.;
    for _ in 0..16 {
        frame_at(&ctx, &mut s, t, vec![]);
        t += 1. / 60.;
    }
    let pos = pos2(312., HEIGHT / 2.);
    let b = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame_at(&ctx, &mut s, t, vec![Event::PointerMoved(pos)]);
    t += 1. / 60.;
    frame_at(&ctx, &mut s, t, vec![b(true)]);
    t += 1. / 60.;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![b(false)]);
    assert_eq!(s.panel, Panel::FolderMenu);
    assert_eq!(big_surface(&out), 1, "switch frame keeps old panel only");
    t += 1. / 60.;
    let (out, _) = frame_at(&ctx, &mut s, t, vec![]);
    assert_eq!(big_surface(&out), 1, "new panel draws one surface");
}

#[test]
fn switching_mode_preserves_window_identity_for_both_modes() {
    let area = Region::between((20, 30), (420, 330)).unwrap();
    let mut s = State {
        mode: Mode::Photo,
        selection: Some(area),
        selection_window: Some(77),
        ..Default::default()
    };
    s.sources.add(
        crate::core::source::SourceKind::Window,
        area,
        Some("77".into()),
    );
    s.switch_mode(Mode::Video);
    assert_eq!(s.selection, Some(area));
    assert_eq!(s.selection_window, Some(77));
    assert_eq!(
        s.sources.selected().unwrap().identity.as_deref(),
        Some("77")
    );
    s.switch_mode(Mode::Photo);
    assert_eq!(s.selection, Some(area));
    assert_eq!(s.selection_window, Some(77));
}

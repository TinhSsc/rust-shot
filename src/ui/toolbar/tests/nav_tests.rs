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
    // Trong thanh chọn vùng, menu Phạm vi giữ nguyên thanh; đổi chế độ chỉ áp
    // dụng khi NAV đang ở dạng thường (không chọn vùng).
    s.selecting = false;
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
fn folded_idle_circle_expands_without_changing_mode() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for mode in [Mode::Photo, Mode::Video] {
        s.mode = mode;
        s.folded = true;
        assert_eq!(s.target_width(), crate::core::layout::CLOSE_SLOT + 48.);
        click(&ctx, &mut s, 24.);
        assert!(!s.folded);
        assert_eq!(s.mode, mode);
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
    assert_eq!(s.target_width(), 360.);
    click(&ctx, &mut s, 264.);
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
fn tab_highlight_follows_current_mode() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        selecting: false,
        ..Default::default()
    };
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    let p = theme::palette(false);
    let has_bg = |out: &FullOutput, x: f32| {
        out.shapes.iter().any(|sh| {
            matches!(&sh.shape, Shape::Rect(rc)
                if rc.fill == p.tab_active && rc.rect.contains(pos2(x, HEIGHT / 2.)))
        })
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(has_bg(&out, 20.), "photo tab stays selected by mode");
    assert!(
        !has_bg(&out, 140.),
        "video tab is not selected in photo mode"
    );
    s.mode = Mode::Video;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(has_bg(&out, 140.), "video tab carries the active wash");
    assert!(!has_bg(&out, 20.), "photo tab loses the wash");
    s.selecting = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(has_bg(&out, 140.), "selecting keeps video tab selected");
    assert!(
        !has_bg(&out, 20.),
        "photo tab stays unselected while selecting"
    );
    assert!(out
        .shapes
        .iter()
        .any(|sh| matches!(&sh.shape, Shape::Text(t)
        if t.galley.text().contains("Ảnh") && t.fallback_color == p.text)));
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

include!("nav_tests.rsinc");

#[test]
fn short_scope_label_renders_untruncated_on_nav() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        find_text(&out, "Vùng").is_some(),
        "short scope label must be painted whole, never truncated"
    );
}

#[test]
fn oversized_scope_label_falls_back_to_icon_only_with_tooltip() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.scope_kind = ScopeKind::Screen;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        find_text(&out, "Toàn màn hình").is_none(),
        "a label that does not fit must switch the button to icon-only, not truncate"
    );
    assert!(
        crate::platform::tooltips::take_hints(&ctx)
            .iter()
            .any(|(_, l)| l.contains("Toàn màn hình")),
        "icon-only fallback keeps the full-name tooltip"
    );
}

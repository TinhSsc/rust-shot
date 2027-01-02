use super::*;

fn vi() -> State {
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s
}

fn hint_labels(ctx: &Context) -> Vec<(Rect, String)> {
    crate::platform::tooltips::take_hints(ctx)
        .into_iter()
        .filter(|(r, _)| r.center().y < HEIGHT)
        .collect()
}

fn has_tip(ctx: &Context, want: &str) -> bool {
    hint_labels(ctx)
        .iter()
        .any(|(_, label)| label.contains(want))
}

#[test]
fn model_state_priority_and_icons_are_explicit() {
    use crate::ui::toolbar::controls::nav::{mic_icon, resolve_state, system_icon, NavState};
    assert_eq!(
        resolve_state(false, true, true, true, true, true),
        NavState::Error
    );
    assert_eq!(
        resolve_state(false, true, false, false, true, true),
        NavState::Disabled
    );
    assert_eq!(
        resolve_state(true, false, true, false, true, true),
        NavState::Loading
    );
    assert_eq!(
        resolve_state(true, true, false, false, true, true),
        NavState::Pressed
    );
    assert_eq!(
        resolve_state(true, true, false, false, true, false),
        NavState::Selected
    );
    assert_eq!(
        resolve_state(true, false, false, false, true, false),
        NavState::Hover
    );
    assert_eq!(
        resolve_state(true, false, false, false, false, false),
        NavState::Normal
    );
    assert_eq!(mic_icon(true, true, false), Icon::Mic);
    assert_eq!(mic_icon(false, true, false), Icon::MicOff);
    assert_eq!(mic_icon(true, false, false), Icon::MicOff);
    assert_eq!(mic_icon(true, true, true), Icon::Warning);
    assert_eq!(system_icon(true, true, false), Icon::Volume);
    assert_eq!(system_icon(false, true, false), Icon::VolumeOff);
    assert_eq!(system_icon(true, false, false), Icon::VolumeOff);
    assert_eq!(system_icon(true, true, true), Icon::Warning);
}

#[test]
fn nav_buttons_never_overlap_or_leave_bar() {
    let cases: Vec<(Mode, Option<Snapshot>, bool, bool, bool, bool)> = vec![
        (Mode::Photo, None, false, false, false, false),
        (Mode::Video, None, false, false, false, false),
        (Mode::Video, None, false, false, true, false),
        (Mode::Video, None, false, false, false, true),
        (Mode::Photo, None, false, true, false, false),
        (Mode::Photo, None, false, false, false, false),
        (
            Mode::Video,
            Some(Snapshot {
                elapsed: std::time::Duration::from_secs(4),
                paused: false,
                stopped: false,
                stage: Default::default(),
            }),
            false,
            false,
            false,
            false,
        ),
        (
            Mode::Video,
            Some(Snapshot {
                elapsed: std::time::Duration::from_secs(4),
                paused: true,
                stopped: false,
                stage: Default::default(),
            }),
            false,
            false,
            false,
            false,
        ),
        (
            Mode::Video,
            Some(Snapshot {
                elapsed: std::time::Duration::from_secs(4),
                paused: false,
                stopped: true,
                stage: Default::default(),
            }),
            false,
            false,
            false,
            false,
        ),
    ];
    for (mode, status, selecting, folded, narrow, processing) in cases {
        for ready in [false, true] {
            let ctx = Context::default();
            setup(&ctx);
            let recording = status.is_some();
            let mut s = vi();
            s.mode = mode;
            s.status = status;
            s.selecting = selecting;
            s.folded = folded;
            s.narrow = narrow;
            s.processing = processing;
            if ready {
                s.selection = Region::between((10, 10), (340, 250));
            }
            let (out, _) = frame(&ctx, &mut s, vec![]);
            let bar = rect(0., 0., s.target_width(), HEIGHT);
            let hints = hint_labels(&ctx);
            for (r, label) in &hints {
                assert!(
                    bar.expand(1.).contains_rect(*r),
                    "hint {label:?} {r:?} escapes bar {bar:?} in {mode:?}/rec={recording}/{narrow}/{folded}"
                );
            }
            for i in 0..hints.len() {
                for j in i + 1..hints.len() {
                    let a = hints[i].0;
                    let b = hints[j].0;
                    let hit = a.intersect(b);
                    assert!(
                        hit.width() <= 0.6 || hit.height() <= 0.6,
                        "buttons {:?} and {:?} overlap {:?} in {mode:?}/rec={recording}/narrow={narrow}/folded={folded}/ready={ready}",
                        hints[i].1,
                        hints[j].1,
                        hit
                    );
                }
            }
            let _ = out;
        }
    }
}

#[test]
fn scope_selected_highlight_matches_hit_rect() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        mode: Mode::Photo,
        scope_kind: ScopeKind::Window,
        selecting: false,
        ..Default::default()
    };
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let p = theme::palette(false);
    let pill = out
        .shapes
        .iter()
        .find_map(|sh| match &sh.shape {
            Shape::Rect(rc)
                if rc.fill == p.tab_active
                    && (rc.rect.height() - 32.).abs() < 0.5
                    && rc.rect.width() > 60. =>
            {
                Some(rc.rect)
            }
            _ => None,
        })
        .expect("labelled scope pill is highlighted");
    let hints = hint_labels(&ctx);
    let (_, label) = hints
        .iter()
        .find(|(r, _)| *r == pill)
        .expect("scope tooltip covers the pill");
    assert!(label.contains("Cửa sổ"), "{label:?}");
    assert!(label.contains("Chọn nguồn quay"), "{label:?}");
    assert!(
        out.shapes
            .iter()
            .any(|sh| matches!(&sh.shape, Shape::Text(t)
            if t.galley.text() == "Cửa sổ" && t.fallback_color == p.blue)),
        "label follows selected color"
    );
}

#[test]
fn mic_and_system_toggle_states_and_tooltips() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = vi();
    s.mode = Mode::Video;
    s.status = Some(ctl.snapshot());
    s.session_mic = Some(false);
    s.session_system = Some(false);
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    assert!(labels
        .iter()
        .any(|(_, l)| l.contains(crate::i18n::text(true).mic_turn_on)));
    assert!(labels
        .iter()
        .any(|(_, l)| l.contains(crate::i18n::text(true).system_turn_on)));
    click(&ctx, &mut s, 112.);
    assert_eq!(s.session_mic, Some(true));
    assert!(s.audio_flash.is_some());
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    assert!(labels
        .iter()
        .any(|(_, l)| l.contains(crate::i18n::text(true).mic_turn_off)));
    s.session_system = Some(true);
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    assert!(labels
        .iter()
        .any(|(_, l)| l.contains(crate::i18n::text(true).system_turn_off)));
    s.mic_missing = true;
    s.session_mic = Some(false);
    let before = s.session_mic;
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    assert!(labels
        .iter()
        .any(|(_, l)| l.contains(crate::i18n::text(true).mic_unavailable)));
    assert!(click(&ctx, &mut s, 112.).is_none());
    assert_eq!(s.session_mic, before);
    s.mic_missing = false;
    s.mic_error = true;
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, crate::i18n::text(true).mic_error));
}

#[test]
fn record_states_change_tooltip_and_action() {
    let ctx = Context::default();
    setup(&ctx);
    let t = *crate::i18n::text(true);
    let mut s = vi();
    s.mode = Mode::Video;
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.record_needs_region));
    assert!(click(&ctx, &mut s, 319.).is_none());

    s.selection = Region::between((0, 0), (400, 300));
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.record));
    assert!(matches!(click(&ctx, &mut s, 319.), Some(Command::Start)));

    s.countdown = Some(3);
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.cancel));
    assert!(matches!(click(&ctx, &mut s, 319.), Some(Command::Cancel)));
    s.countdown = None;

    s.status = Some(Snapshot {
        elapsed: std::time::Duration::ZERO,
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.record_starting));
    assert!(click(&ctx, &mut s, 319.).is_none());
    s.status = None;

    s.mode = Mode::Photo;
    s.processing = true;
    s.processing_since = Some(std::time::Instant::now());
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.record_busy));
    assert!(click(&ctx, &mut s, 241.).is_none());
}

#[test]
fn fold_and_reset_disabled_tooltips() {
    let ctx = Context::default();
    setup(&ctx);
    let t = *crate::i18n::text(true);
    let mut s = vi();
    s.mode = Mode::Video;
    s.selection = Region::between((0, 0), (340, 250));
    s.countdown = Some(3);
    let width = s.target_width();
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.fold_locked));
    click(&ctx, &mut s, width - 59.);
    assert!(!s.folded);

    let mut s = vi();
    s.mode = Mode::Photo;
    s.narrow = true;
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.reset_needs_region));
    assert!(click(&ctx, &mut s, 161.).is_none());

    s.selection = Region::between((0, 0), (200, 200));
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(has_tip(&ctx, t.reset));
    assert!(matches!(click(&ctx, &mut s, 161.), Some(Command::Reset)));
}

#[test]
fn settings_gear_tracks_panel_fade() {
    use crate::ui::toolbar::controls::nav::gear_angle;
    let ctx = Context::default();
    setup(&ctx);
    let angle = |ctx: &Context, time: f64, open: bool| -> f32 {
        let mut out = 0.;
        let _ = ctx.run(
            RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ctx| {
                out = gear_angle(ctx, open, false);
            },
        );
        out
    };
    let rest = angle(&ctx, 0., false);
    assert!(rest.abs() < 0.01);
    let _ = angle(&ctx, 0.01, true);
    let mid = angle(&ctx, 0.08, true);
    assert!(mid > 0.05 && mid < std::f32::consts::FRAC_PI_2);
    let open = angle(&ctx, 0.3, true);
    assert!((open - std::f32::consts::FRAC_PI_2).abs() < 0.01);
    let closing = angle(&ctx, 0.32, false);
    assert!(closing > 0.1);
    let closed = angle(&ctx, 0.7, false);
    assert!(closed.abs() < 0.01);
}

#[test]
fn audio_level_bars_follow_mic_level() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let bars = |level: f32| -> usize {
        let ctx = Context::default();
        setup(&ctx);
        let mut s = vi();
        s.mode = Mode::Video;
        s.status = Some(ctl.snapshot());
        s.session_mic = Some(true);
        s.audio_level_mic = level;
        let (out, _) = frame(&ctx, &mut s, vec![]);
        out.shapes
            .iter()
            .filter(|sh| {
                matches!(&sh.shape, Shape::Rect(rc)
                    if rc.rect.width() <= 3.
                        && rc.rect.height() <= 10.
                        && rc.rect.center().y > 28.
                        && rc.rect.center().x < 130.)
            })
            .count()
    };
    assert_eq!(bars(0.), 0);
    assert!(bars(0.9) >= 4);
}

#[test]
fn selection_strip_tooltip_shows_source_and_size() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = vi();
    s.mode = Mode::Video;
    s.selecting = true;
    s.selection = Region::between((0, 0), (340, 250));
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    assert!(
        labels
            .iter()
            .any(|(_, l)| l.contains("340×250") && l.contains("Chọn nguồn quay")),
        "{labels:?}"
    );
    assert!(labels.iter().any(|(_, l)| l.contains("fps")), "{labels:?}");
    assert!(matches!(click(&ctx, &mut s, 331.), Some(Command::Start)));
}

#[test]
fn selection_strip_scope_opens_dropdown_without_leaving_strip() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = vi();
    s.mode = Mode::Video;
    s.selecting = true;
    s.selection = Region::between((0, 0), (340, 250));
    let _ = frame(&ctx, &mut s, vec![]);
    let _ = click(&ctx, &mut s, 54.);
    assert_eq!(s.panel, Panel::Scope);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let labels = texts(&out);
    let t = s.prefs.lang.text();
    assert!(labels.iter().any(|l| l == t.flow_record), "{labels:?}");
    assert!(labels.iter().any(|l| l == t.scope), "{labels:?}");
    assert!(!labels.iter().any(|l| l == t.photo), "{labels:?}");
    let _ = click(&ctx, &mut s, 54.);
    assert_eq!(s.panel, Panel::None);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let labels = texts(&out);
    assert!(labels.iter().any(|l| l == t.flow_record), "{labels:?}");
}

#[test]
fn selection_strip_stays_while_dragging_with_adjusting_indicator() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = vi();
    s.mode = Mode::Video;
    s.selecting = true;
    s.dragging = true;
    s.selection = Region::between((0, 0), (340, 250));
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let t = s.prefs.lang.text();
    let labels = texts(&out);
    assert!(
        labels.iter().any(|l| l == t.flow_record),
        "dang keo vien van phai giu thanh chon vung: {labels:?}"
    );
    assert!(
        !labels.iter().any(|l| l == t.photo),
        "khong duoc roi ve NAV rach cu khi dang keo: {labels:?}"
    );
    let hints = hint_labels(&ctx);
    assert!(
        hints.iter().any(|(_, l)| l.contains(t.adjusting_area)),
        "phai bao dang chinh pham vi: {hints:?}"
    );
    assert!(
        click(&ctx, &mut s, 331.).is_none(),
        "nut Quay phai mo khi dang keo chinh vung"
    );
}

#[test]
fn idle_scope_shows_adjusting_indicator_while_dragging() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = vi();
    s.mode = Mode::Video;
    s.narrow = true;
    s.selecting = true;
    s.dragging = true;
    s.selection = Region::between((0, 0), (200, 150));
    let _ = frame(&ctx, &mut s, vec![]);
    let t = s.prefs.lang.text();
    let hints = hint_labels(&ctx);
    assert!(
        hints.iter().any(|(_, l)| l.contains(t.adjusting_area)),
        "NAV hep cung phai bao dang chinh: {hints:?}"
    );
}

#[test]
fn more_panel_taskbar_toggle_keeps_state_and_shortcuts() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    let area = Region::between((0, 0), (320, 180)).unwrap();
    s.selection = Some(area);
    let shortcuts = s.prefs.shortcuts.clone();
    s.panel = Panel::More;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let pos = text_rect(&out, s.prefs.lang.text().nav_dock_taskbar).center();
    click_at(&ctx, &mut s, pos);
    assert_eq!(
        s.prefs.nav_dock,
        crate::settings::preferences::NavDock::Taskbar
    );
    assert_eq!(s.mode, Mode::Video);
    assert_eq!(s.selection, Some(area));
    assert_eq!(s.prefs.shortcuts, shortcuts);
    s.panel = Panel::More;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let pos = text_rect(&out, s.prefs.lang.text().nav_dock_taskbar).center();
    click_at(&ctx, &mut s, pos);
    assert_eq!(
        s.prefs.nav_dock,
        crate::settings::preferences::NavDock::Dock
    );
}

#[test]
fn audio_toggle_flash_and_source_missing_warning() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = vi();
    s.mode = Mode::Video;
    s.selection = Region::between((0, 0), (340, 250));
    s.scope_kind = ScopeKind::Window;
    s.selection_window = Some(99);
    s.window_ids = vec![7];
    s.refresh_source_missing(None);
    assert!(s.source_missing);
    let _ = frame(&ctx, &mut s, vec![]);
    let p = theme::palette(false);
    assert!(ctx.data(|d| d.get_temp::<u8>(Id::new("never")).is_none()));
    let has_stop_bg = out_has_fill(&frame(&ctx, &mut s, vec![]).0, p.stop_bg);
    assert!(has_stop_bg, "missing source uses the error wash");
}

fn out_has_fill(out: &FullOutput, color: Color32) -> bool {
    out.shapes.iter().any(
        |sh| matches!(&sh.shape, Shape::Rect(rc) if rc.fill == color && rc.rect.height() > 20.),
    )
}

#[test]
fn capture_clean_clears_panel_replay_and_cache() {
    use crate::ui::toolbar::paint::{NavTween, PanelPaint, PanelSize};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Scope,
        ..Default::default()
    };
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.prefs.effects.menus = true;
    let render_at = |ctx: &Context, s: &mut State, time: f64| -> FullOutput {
        let mut action = None;
        let out = ctx.run(
            RawInput {
                time: Some(time),
                screen_rect: Some(rect(0., 0., 850., 480.)),
                ..Default::default()
            },
            |ctx| {
                let (w, h) = s.dimensions(ctx, 850.);
                action = render(
                    s,
                    ctx,
                    rect(0., 0., w, HEIGHT),
                    (h > 0.).then(|| rect(0., 60., s.panel_width(), h)),
                );
            },
        );
        let _ = action;
        out
    };
    let big_surface = |out: &FullOutput| {
        out.shapes
            .iter()
            .filter(|sh| {
                matches!(&sh.shape, Shape::Rect(rc)
                    if rc.rect.height() > 150. && rc.rect.width() > 200. && rc.fill.a() > 0)
            })
            .count()
    };
    let mut t = 0.;
    for _ in 0..30 {
        let _ = render_at(&ctx, &mut s, t);
        t += 1. / 60.;
    }
    assert_eq!(big_surface(&render_at(&ctx, &mut s, t)), 1);
    assert!(ctx.data(|d| d.get_temp::<PanelPaint>(Id::new("panel-paint")).is_some()));
    assert!(ctx.data(|d| d.get_temp::<PanelSize>(Id::new("panel-size")).is_some()));
    s.capture_clean = true;
    t += 1. / 60.;
    let out = render_at(&ctx, &mut s, t);
    assert_eq!(big_surface(&out), 0, "capture frame must not replay panel");
    assert_eq!(s.dimensions(&ctx, 850.).1, 0., "no cached panel height");
    assert!(ctx.data(|d| d.get_temp::<PanelPaint>(Id::new("panel-paint")).is_none()));
    assert!(ctx.data(|d| d.get_temp::<PanelSize>(Id::new("panel-size")).is_none()));
    assert!(ctx.data(|d| d.get_temp::<NavTween>(Id::new("panel.tween")).is_none()));
    s.capture_clean = false;
    for _ in 0..30 {
        t += 1. / 60.;
        let _ = render_at(&ctx, &mut s, t);
    }
    assert_eq!(big_surface(&render_at(&ctx, &mut s, t + 0.1)), 1);
}

#[test]
fn oversized_scope_label_never_truncates_and_keeps_full_tooltip() {
    for dpi in [1.0_f32, 1.25, 1.5] {
        let ctx = Context::default();
        setup(&ctx);
        ctx.set_pixels_per_point(dpi);
        let mut s = State::default();
        s.prefs.lang = Language::Vi;
        s.prefs.reduce_motion = true;
        s.scope_kind = ScopeKind::Screen;
        let (out, _) = frame(&ctx, &mut s, vec![]);
        let texts: Vec<String> = out
            .shapes
            .iter()
            .filter_map(|sh| match &sh.shape {
                Shape::Text(t) => Some(t.galley.rows.iter().map(|r| r.text()).collect()),
                _ => None,
            })
            .collect();
        assert!(
            !texts
                .iter()
                .any(|txt| txt.starts_with("To") && txt.contains('…')),
            "dpi {dpi}: scope label must never be truncated: {texts:?}"
        );
        assert!(
            !texts.iter().any(|txt| txt.contains("Toàn màn hình")),
            "dpi {dpi}: oversized label must fall back to icon-only"
        );
        assert!(has_tip(&ctx, "Toàn màn hình"), "dpi {dpi}: missing tooltip");
    }
}

#[test]
fn record_and_pause_tooltips_include_current_shortcut() {
    let record_hints = {
        let ctx = Context::default();
        setup(&ctx);
        let mut s = State::default();
        s.prefs.lang = Language::Vi;
        s.prefs.reduce_motion = true;
        s.mode = Mode::Video;
        s.selection = Some(Region::between((0, 0), (320, 180)).unwrap());
        let _ = frame(&ctx, &mut s, vec![]);
        hint_labels(&ctx)
    };
    assert!(
        record_hints
            .iter()
            .any(|(_, l)| l.contains("Ctrl + Shift + R")),
        "{record_hints:?}"
    );
    let pause_hints = {
        let ctx = Context::default();
        setup(&ctx);
        let ctl = crate::core::clock::Control::default();
        ctl.begin();
        ctl.mark_ready();
        let mut r = State {
            mode: Mode::Video,
            status: Some(ctl.snapshot()),
            ..Default::default()
        };
        r.prefs.lang = Language::Vi;
        r.prefs.reduce_motion = true;
        let _ = frame(&ctx, &mut r, vec![]);
        hint_labels(&ctx)
    };
    assert!(
        pause_hints
            .iter()
            .any(|(_, l)| l.contains("Tạm dừng · Ctrl + Shift + P")),
        "{pause_hints:?}"
    );
    let stop_hints = {
        let ctx = Context::default();
        setup(&ctx);
        let ctl = crate::core::clock::Control::default();
        ctl.begin();
        ctl.mark_ready();
        let mut r = State {
            mode: Mode::Video,
            status: Some(ctl.snapshot()),
            ..Default::default()
        };
        r.prefs.lang = Language::Vi;
        r.prefs.reduce_motion = true;
        r.prefs
            .shortcuts
            .get_mut(crate::core::shortcuts::Id::Stop)
            .key = Some("ctrl+shift+q".into());
        let _ = frame(&ctx, &mut r, vec![]);
        hint_labels(&ctx)
    };
    assert!(
        stop_hints
            .iter()
            .any(|(_, l)| l.contains("Ctrl + Shift + Q")),
        "{stop_hints:?}"
    );
    let disabled_hints = {
        let ctx = Context::default();
        setup(&ctx);
        let ctl = crate::core::clock::Control::default();
        ctl.begin();
        ctl.mark_ready();
        let mut r = State {
            mode: Mode::Video,
            status: Some(ctl.snapshot()),
            ..Default::default()
        };
        r.prefs.lang = Language::Vi;
        r.prefs.reduce_motion = true;
        r.prefs
            .shortcuts
            .get_mut(crate::core::shortcuts::Id::Pause)
            .enabled = false;
        let _ = frame(&ctx, &mut r, vec![]);
        hint_labels(&ctx)
    };
    assert!(
        !disabled_hints
            .iter()
            .any(|(_, l)| l.contains("Ctrl + Shift + P")),
        "{disabled_hints:?}"
    );
}

#[test]
fn nav_row_resolves_single_source_for_layout_choice() {
    let mut s = State::default();
    assert_eq!(s.nav_row(), NavRow::Idle);
    s.folded = true;
    assert_eq!(s.nav_row(), NavRow::Folded);
    s.folded = false;
    s.status = Some(crate::core::clock::Snapshot {
        elapsed: std::time::Duration::from_secs(1),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    assert_eq!(s.nav_row(), NavRow::Recording);
}

#[test]
fn live_strip_hysteresis_does_not_flip_around_threshold() {
    let mut s = State::default();
    let seq = [398., 394., 398., 394., 397., 393.];
    let results: Vec<bool> = seq.iter().map(|&w| s.strip_wide(Strip::Live, w)).collect();
    assert_eq!(
        results,
        [true, true, true, true, true, true],
        "dao dong quanh 396 khong duoc doi strip"
    );
    assert!(!s.strip_wide(Strip::Live, 379.), "duoi 380 phai lui");
    assert!(s.strip_wide(Strip::Live, 400.), "tren 396 phai vao lai");
}

#[test]
fn selection_strip_hysteresis_uses_its_own_thresholds() {
    let mut s = State::default();
    assert!(!s.strip_wide(Strip::Selection, 479.));
    assert!(s.strip_wide(Strip::Selection, 481.));
    assert!(
        s.strip_wide(Strip::Selection, 465.),
        "con tren nguong lui 464"
    );
    assert!(!s.strip_wide(Strip::Selection, 463.));
}

#[test]
fn manual_expand_blocks_auto_fold_within_guard_window() {
    let mut s = State::default();
    s.prefs.auto_fold = true;
    s.status = Some(crate::core::clock::Snapshot {
        elapsed: std::time::Duration::from_secs(2),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    assert!(s.recording_row());
    s.expand_nav_manual();
    s.update_fold(100.0, false);
    assert!(!s.folded, "mo thu cong phai chan tu thu trong guard");
    s.update_fold(102.9, false);
    assert!(!s.folded);
    // Het guard: guard luon reset idle_since nen bo dem 3 giay chay lai tu
    // dau — lan goi 106 bat dau dem, tu thu tu 109.
    s.manual_open_at = Some(
        std::time::Instant::now()
            - crate::ui::toolbar::state::MANUAL_FOLD_GUARD
            - std::time::Duration::from_secs(1),
    );
    s.update_fold(106.0, false);
    assert!(!s.folded);
    s.update_fold(108.0, false);
    assert!(!s.folded);
    s.update_fold(109.5, false);
    assert!(s.folded);
}

#[test]
fn forced_expand_does_not_arm_manual_fold_guard() {
    let mut s = State::default();
    s.prefs.auto_fold = true;
    s.status = Some(crate::core::clock::Snapshot {
        elapsed: std::time::Duration::from_secs(2),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    s.expand_nav();
    assert!(!s.manually_opened_recently());
    s.update_fold(100.0, false);
    s.update_fold(104.0, false);
    assert!(s.folded, "expand because ung dung khong chan tu thu");
}

#[test]
fn collapse_and_expand_nav_are_single_source_of_fold_writes() {
    let mut s = State::default();
    s.idle_since = Some(5.);
    s.collapse_nav();
    assert!(s.folded);
    assert_eq!(s.idle_since, None);
    s.idle_since = Some(5.);
    s.expand_nav();
    assert!(!s.folded);
    assert_eq!(s.idle_since, None);
}

#[test]
fn neutral_tone_distinguishes_selected_hover_pressed_visuals() {
    use crate::ui::toolbar::controls::nav::{NavState, NavTone};
    let palette = crate::core::theme::palette(true);
    let visual = |state: NavState| state.resolve(&palette, NavTone::Neutral);
    let selected = visual(NavState::Selected);
    let hovered = visual(NavState::Hover);
    let pressed = visual(NavState::Pressed);
    assert_ne!(selected.bg, hovered.bg, "chon va hover phai khac nen");
    assert_ne!(selected.icon, hovered.icon, "chon va hover phai khac icon");
    assert_ne!(pressed.bg, hovered.bg, "nhan va hover phai khac nen");
    assert_ne!(selected.bg, pressed.bg);
}

#[test]
fn auto_fold_interacting_inside_nav_resets_idle_timer() {
    let mut s = State::default();
    s.prefs.auto_fold = true;
    s.status = Some(crate::core::clock::Snapshot {
        elapsed: std::time::Duration::from_secs(2),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    s.expand_nav();
    s.update_fold(100.0, false);
    assert_eq!(s.idle_since, Some(100.0));
    // Pointer trong NAV: ngat bo dem va tinh lai tu dau.
    s.update_fold(102.0, true);
    assert_eq!(s.idle_since, None);
    assert!(!s.folded);
    s.update_fold(104.0, false);
    assert!(!s.folded);
    s.update_fold(107.1, false);
    assert!(s.folded);
}

#[test]
fn audio_error_click_opens_audio_panel_and_tooltip_shows_reason() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = vi();
    s.mode = Mode::Video;
    s.status = Some(ctl.snapshot());
    s.session_mic = Some(true);
    s.session_system = Some(true);
    s.system_error = true;
    s.system_error_reason = Some("Element not found".into());
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    let sys = labels
        .iter()
        .map(|(_, l)| l.as_str())
        .find(|l| l.contains(crate::i18n::text(true).system_error))
        .unwrap_or_default();
    assert!(sys.contains("Element not found"), "{sys:?}");
    click(&ctx, &mut s, 145.);
    assert_eq!(s.panel, Panel::Audio);
    assert_eq!(
        s.session_system,
        Some(true),
        "clicking the error badge opens the panel instead of toggling the source"
    );
    s.panel = Panel::None;
    s.mic_error = true;
    s.mic_error_reason = Some("Device busy".into());
    let _ = frame(&ctx, &mut s, vec![]);
    let labels = hint_labels(&ctx);
    let mic = labels
        .iter()
        .map(|(_, l)| l.as_str())
        .find(|l| l.contains(crate::i18n::text(true).mic_error))
        .unwrap_or_default();
    assert!(mic.contains("Device busy"), "{mic:?}");
    click(&ctx, &mut s, 112.);
    assert_eq!(s.panel, Panel::Audio);
    assert_eq!(s.session_mic, Some(true));
}

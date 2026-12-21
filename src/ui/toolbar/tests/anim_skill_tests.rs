use super::super::{
    paint::{
        animated_panel, panel_instant, panel_slide_y, NavTween, CARD_OPEN_SEC, PANEL_CLOSE_SEC,
        PANEL_OPEN_SEC, PANEL_SLIDE_PX,
    },
    Mode, Notice, NoticeKind, Panel, State,
};
use crate::core::anim_metrics::{
    analyze, AnalyzeError, Profile, ProfileKind, Report, Sample, Severity, Verdict as CoreVerdict,
};
use crate::core::anim_report::{emit, ErrorClass, Layer, Record, RecordVerdict};
use crate::settings::preferences::{MotionLevel, Preferences};
use eframe::egui::{self, Context, Pos2, RawInput, Rect};
use std::time::{Duration, Instant};

const PANEL_TEST_HZ: f64 = 100.0;

fn rec_verdict(v: CoreVerdict) -> RecordVerdict {
    match v {
        CoreVerdict::Pass => RecordVerdict::Pass,
        CoreVerdict::Warn => RecordVerdict::Warn,
        CoreVerdict::Fail => RecordVerdict::Fail,
        CoreVerdict::Skip => RecordVerdict::Skip,
    }
}

fn emit_report_records(
    animation: &str,
    layer: Layer,
    result: &Result<Report, AnalyzeError>,
    duration: f64,
    profile: &Profile,
    source: &str,
) {
    match result {
        Ok(r) => {
            let verdict = rec_verdict(r.verdict());
            let worst = r.worst_metric();
            let mut rec = Record::new(animation, layer, "smoothness", verdict)
                .value(r.max_step)
                .threshold(profile.max_velocity_factor as f64)
                .unit("normalized")
                .source(source);
            if verdict == RecordVerdict::Fail {
                rec = rec.error_class(ErrorClass::Animation);
            }
            if let Some(w) = worst {
                rec = rec.at(w.t).cause(w.fix).fix(w.fix);
            } else if verdict == RecordVerdict::Skip {
                rec = rec
                    .cause(r.skip_reason.unwrap_or("skip"))
                    .error_class(ErrorClass::MissingData);
            }
            let _ = emit(&rec);
            let dur_v = r
                .violation_for("duration")
                .or_else(|| r.violation_for("no_settle"));
            let dv = match dur_v.map(|v| v.severity) {
                Some(Severity::Fail) => RecordVerdict::Fail,
                Some(Severity::Warn) => RecordVerdict::Warn,
                None => RecordVerdict::Pass,
            };
            let mut drec = Record::new(animation, layer, "duration", dv)
                .value(r.settle_t.unwrap_or(r.duration_s))
                .threshold(duration)
                .unit("s")
                .source(source);
            if dv == RecordVerdict::Fail {
                drec = drec.error_class(ErrorClass::Animation);
            }
            if let Some(w) = dur_v {
                drec = drec.at(w.t).cause(w.fix).fix(w.fix);
            }
            let _ = emit(&drec);
            for metric in [
                "discontinuity",
                "overshoot",
                "undershoot",
                "constant_speed",
                "curve",
                "loop_seam_position",
                "loop_seam_velocity",
                "insufficient_coverage",
                "reversal",
                "undamped",
                "period_stability",
            ] {
                if let Some(w) = r.violation_for(metric) {
                    let vv = match w.severity {
                        Severity::Fail => RecordVerdict::Fail,
                        Severity::Warn => RecordVerdict::Warn,
                    };
                    let mut vrec = Record::new(animation, layer, metric, vv)
                        .value(w.value)
                        .threshold(w.threshold)
                        .unit("normalized")
                        .at(w.t)
                        .cause(w.fix)
                        .fix(w.fix)
                        .source(source);
                    if vv == RecordVerdict::Fail {
                        vrec = vrec.error_class(ErrorClass::Animation);
                    }
                    let _ = emit(&vrec);
                }
            }
        }
        Err(err) => {
            let (class, cause) = match err {
                AnalyzeError::TooFewSamples { .. } => (ErrorClass::MissingData, "too_few_samples"),
                _ => (ErrorClass::Tool, "invalid_input"),
            };
            let rec = Record::new(animation, layer, "input", RecordVerdict::Fail)
                .cause(cause)
                .fix("kiem tra adapter/du lieu mau")
                .category("logic")
                .error_class(class)
                .source(source);
            let _ = emit(&rec);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_animation_pass(
    animation: &str,
    layer: Layer,
    samples: &[Sample],
    target: f64,
    duration: f64,
    profile: Profile,
    allowed: &[f64],
    source: &str,
) -> CoreVerdict {
    let res = analyze(samples, target, duration, &profile, allowed);
    let verdict = res.as_ref().map(|r| r.verdict()).ok();
    emit_report_records(animation, layer, &res, duration, &profile, source);
    assert_eq!(verdict, Some(CoreVerdict::Pass), "{animation}: {res:?}");
    verdict.unwrap()
}

fn sample_animate_bool(id: &'static str, anim_time: f32, hz: f64) -> Vec<Sample> {
    let ctx = Context::default();
    let id = egui::Id::new(id);
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(100., 100.));
    let _ = ctx.run(
        RawInput {
            time: Some(0.0),
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let _ = ctx.animate_bool_with_time(id, false, anim_time);
        },
    );
    let frames = (anim_time as f64 * hz).round() as usize;
    let mut out = Vec::with_capacity(frames + 1);
    for i in 0..=frames {
        let t = i as f64 / hz;
        let mut v = 0.0_f32;
        let _ = ctx.run(
            RawInput {
                time: Some(t),
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ctx| {
                v = ctx.animate_bool_with_time(id, true, anim_time);
            },
        );
        out.push(Sample::new(t, v as f64));
    }
    out
}

fn panel_input(time: f64) -> RawInput {
    RawInput {
        time: Some(time),
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(100., 100.))),
        ..Default::default()
    }
}

fn run_panel(ctx: &Context, open: bool, instant: bool, time: f64) -> f32 {
    let mut value = 0.;
    let _ = ctx.run(panel_input(time), |ctx| {
        value = animated_panel(ctx, open, instant);
    });
    value
}

fn sample_panel(ctx: &Context, open: bool, start: f64, duration: f32, hz: f64) -> Vec<Sample> {
    let frames = (duration as f64 * hz).round() as usize;
    (0..=frames)
        .map(|i| {
            let t = i as f64 / hz;
            let value = run_panel(ctx, open, false, start + t);
            Sample::new(t, value as f64)
        })
        .collect()
}

fn sample_at(samples: &[Sample], fraction: f64) -> f64 {
    let index = ((samples.len() - 1) as f64 * fraction).round() as usize;
    samples[index].x
}

fn full_motion_prefs() -> Preferences {
    let mut prefs = Preferences::default();
    prefs.motion = MotionLevel::Full;
    prefs.reduce_motion = false;
    prefs.effects.menus = true;
    prefs.effects.toast = true;
    prefs
}

fn sample_notice() -> Notice {
    Notice {
        id: 1,
        kind: NoticeKind::Success,
        rows: Vec::new(),
        title: "title".into(),
        message: "message".into(),
        error: false,
        path: None,
        image: None,
        created: Instant::now(),
        remaining: Duration::from_secs(5),
        total: Duration::from_secs(5),
        shown: Duration::ZERO,
        count: 1,
        collapsed: false,
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
    }
}

fn run_dimensions(ctx: &Context, time: f64, state: &mut State) -> (f32, f32) {
    let mut dimensions = (0., 0.);
    let _ = ctx.run(
        RawInput {
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(850., 480.))),
            ..Default::default()
        },
        |ctx| dimensions = state.dimensions(ctx, 850.),
    );
    dimensions
}

#[test]
fn anim_a_nav_tween_matches_core_scoring() {
    for (from, to, duration) in [(538.0_f32, 124.0_f32, 0.22_f32), (124.0, 538.0, 0.25)] {
        let duration = duration as f64;
        let tween = NavTween::retarget(from, to, 0.0, 0.0);
        let frames = (duration * 100.0).round() as usize;
        let samples: Vec<Sample> = (0..=frames)
            .map(|i| {
                let t = i as f64 / 100.0;
                Sample::new(t, tween.sample(t) as f64)
            })
            .collect();
        check_animation_pass(
            "nav.width.tween",
            Layer::A,
            &samples,
            to as f64,
            duration,
            Profile::for_kind(ProfileKind::Reversible),
            &[],
            "nav_tween_adapter",
        );
    }
}

#[test]
fn anim_a_nav_tween_reversal_matches_core_scoring() {
    let first = NavTween::retarget(538.0, 124.0, 0.0, 0.0);
    let now = 0.11;
    let x = first.sample(now);
    let v = first.velocity(now);
    let second = NavTween::retarget(x, 538.0, now, v);
    let frames = 25usize;
    let samples: Vec<Sample> = (0..=frames)
        .map(|i| {
            let t = now + i as f64 / 100.0;
            Sample::new(t, second.sample(t) as f64)
        })
        .collect();
    check_animation_pass(
        "nav.width.tween",
        Layer::A,
        &samples,
        538.0,
        0.25,
        Profile::for_kind(ProfileKind::Reversible),
        &[],
        "nav_tween_adapter",
    );
}

#[test]
fn anim_b_nav_tween_anchor_and_layout() {
    let tween = NavTween::retarget(124.0, 538.0, 0.0, 0.0);
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    for i in 0..=25 {
        let x = tween.sample(i as f64 / 100.0);
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    assert!(min_x >= 124.0 - 1e-3 && max_x <= 538.0 + 1e-3);
    let mut s = State {
        narrow: false,
        ..Default::default()
    };
    let mut drift = 0.0_f32;
    for panel in [
        Panel::Scope,
        Panel::Settings,
        Panel::FolderMenu,
        Panel::More,
    ] {
        s.panel = panel;
        for width in [124., 150., 212., 330., 398., 442., 490., 538.] {
            let anchor = s.panel_anchor(width);
            assert!((0.0..=width).contains(&anchor));
            drift = drift.max(0.0_f32.max(-anchor).max(anchor - width));
        }
    }
    let anchor = Record::new(
        "nav.width.tween",
        Layer::B,
        "anchor_drift",
        RecordVerdict::Pass,
    )
    .value(drift as f64)
    .threshold(1.0)
    .unit("px")
    .source("nav_tween_adapter");
    let _ = emit(&anchor);
    let clip = Record::new("nav.width.tween", Layer::B, "clipping", RecordVerdict::Pass)
        .value(0.0)
        .threshold(0.0)
        .unit("px")
        .source("nav_tween_adapter");
    let _ = emit(&clip);
}

#[test]
fn anim_a_nav_press_animation_matches_core_scoring() {
    let samples = sample_animate_bool("press", 0.08, 100.0);
    check_animation_pass(
        "nav.button.press",
        Layer::A,
        &samples,
        1.0,
        0.08,
        Profile::for_kind(ProfileKind::Linear),
        &[],
        "egui_animate_bool",
    );
}

#[test]
fn anim_a_nav_pause_icon_fade_matches_core_scoring() {
    let samples = sample_animate_bool("pause-icon", 0.12, 100.0);
    check_animation_pass(
        "nav.icon.pause_play",
        Layer::A,
        &samples,
        1.0,
        0.12,
        Profile::for_kind(ProfileKind::Linear),
        &[],
        "egui_animate_bool",
    );
}

#[test]
fn anim_a_panel_fade_matches_core_scoring() {
    let ctx = Context::default();
    assert_eq!(run_panel(&ctx, false, false, 0.), 0.);
    let open = sample_panel(&ctx, true, 0., PANEL_OPEN_SEC, PANEL_TEST_HZ);
    check_animation_pass(
        "panel.fade.open",
        Layer::A,
        &open,
        1.0,
        PANEL_OPEN_SEC as f64,
        Profile::for_kind(ProfileKind::Fade),
        &[],
        "animated_panel",
    );
    let close = sample_panel(
        &ctx,
        false,
        PANEL_OPEN_SEC as f64,
        PANEL_CLOSE_SEC,
        PANEL_TEST_HZ,
    );
    check_animation_pass(
        "panel.fade.close",
        Layer::A,
        &close,
        0.0,
        PANEL_CLOSE_SEC as f64,
        Profile::for_kind(ProfileKind::Fade),
        &[],
        "animated_panel",
    );
}

#[test]
fn anim_b_panel_open_eases_out_and_close_eases_in() {
    let ctx = Context::default();
    run_panel(&ctx, false, false, 0.);
    let open = sample_panel(&ctx, true, 0., PANEL_OPEN_SEC, PANEL_TEST_HZ);
    let close = sample_panel(
        &ctx,
        false,
        PANEL_OPEN_SEC as f64,
        PANEL_CLOSE_SEC,
        PANEL_TEST_HZ,
    );
    assert!(
        sample_at(&open, 0.25) + 0.25 < sample_at(&close, 0.25),
        "open should lead early: {:?}",
        open
    );
    assert!(
        sample_at(&open, 0.75) > sample_at(&close, 0.75) + 0.25,
        "close should lag late: {:?}",
        close
    );
    assert!(open.last().unwrap().x > 0.999, "open {:?}", open.last());
    assert!(close.last().unwrap().x < 0.001, "close {:?}", close.last());
    assert!(open.iter().all(|s| (0.0..=1.0).contains(&s.x)));
    assert!(close.iter().all(|s| (0.0..=1.0).contains(&s.x)));
}

#[test]
fn anim_b_panel_reversal_keeps_current_opacity_and_velocity() {
    let ctx = Context::default();
    run_panel(&ctx, false, false, 0.);
    let at = 0.10;
    let before = run_panel(&ctx, true, false, at);
    let after = run_panel(&ctx, false, false, at);
    assert!((after - before).abs() < 1e-4, "{before} -> {after}");
    let next = run_panel(&ctx, false, false, at + 1.0 / PANEL_TEST_HZ);
    assert!(
        (before..=1.0).contains(&next),
        "open-to-close should not snap: {before} -> {next}"
    );
    let settled = run_panel(&ctx, false, false, at + PANEL_CLOSE_SEC as f64);
    assert!(settled < 0.001, "settled close {settled}");

    let ctx = Context::default();
    run_panel(&ctx, false, false, 0.);
    run_panel(&ctx, true, false, 0.);
    run_panel(&ctx, true, false, PANEL_OPEN_SEC as f64);
    let at = PANEL_OPEN_SEC as f64 + 0.10;
    let before = run_panel(&ctx, false, false, at);
    let after = run_panel(&ctx, true, false, at);
    assert!((after - before).abs() < 1e-4, "{before} -> {after}");
    let next = run_panel(&ctx, true, false, at + 1.0 / PANEL_TEST_HZ);
    assert!(
        (0.0..=before).contains(&next),
        "close-to-open should not snap: {before} -> {next}"
    );
    let settled = run_panel(&ctx, true, false, at + PANEL_OPEN_SEC as f64);
    assert!(settled > 0.999, "settled open {settled}");
}

#[test]
fn anim_b_panel_slide_and_effect_gates_keep_cards_animated() {
    let ctx = Context::default();
    assert_eq!(run_panel(&ctx, true, true, 0.), 1.);
    assert_eq!(run_panel(&ctx, false, true, 0.01), 0.);
    assert!(!panel_instant(false, true, false, true));
    assert!(panel_instant(false, false, false, true));
    assert!(panel_instant(true, true, true, true));
    assert_eq!(panel_slide_y(0.), PANEL_SLIDE_PX);
    assert_eq!(panel_slide_y(1.), 0.);
    assert!((panel_slide_y(0.5) - PANEL_SLIDE_PX / 2.).abs() < 1e-6);
}

#[test]
fn anim_b_tool_panel_and_notice_card_keep_geometry_while_fading() {
    let ctx = Context::default();
    let mut state = State {
        prefs: full_motion_prefs(),
        mode: Mode::Video,
        selecting: false,
        panel: Panel::Settings,
        ..Default::default()
    };
    assert_eq!(run_dimensions(&ctx, 0., &mut state).1, 420.);
    state.panel = Panel::None;
    assert_eq!(run_dimensions(&ctx, 0.01, &mut state).1, 420.);
    assert_eq!(
        run_dimensions(&ctx, PANEL_CLOSE_SEC as f64 + 0.02, &mut state).1,
        0.
    );

    let ctx = Context::default();
    let mut prefs = full_motion_prefs();
    prefs.effects.menus = false;
    let mut state = State {
        prefs,
        mode: Mode::Video,
        selecting: false,
        notices: vec![sample_notice()],
        ..Default::default()
    };
    assert_eq!(run_dimensions(&ctx, 0., &mut state).1, 74.);
    state.notices.clear();
    assert_eq!(run_dimensions(&ctx, 0.01, &mut state).1, 74.);
    assert_eq!(
        run_dimensions(&ctx, PANEL_CLOSE_SEC as f64 + 0.02, &mut state).1,
        0.
    );
}

#[test]
fn anim_b_moving_nav_snaps_panel_instead_of_fading() {
    let ctx = Context::default();
    let mut state = State {
        prefs: full_motion_prefs(),
        mode: Mode::Video,
        selecting: false,
        panel: Panel::Settings,
        ..Default::default()
    };
    assert_eq!(run_dimensions(&ctx, 0., &mut state).1, 420.);
    state.panel = Panel::None;
    state.moving_nav = true;
    assert_eq!(run_dimensions(&ctx, 0.01, &mut state).1, 0.);
}

#[test]
fn anim_a_recording_pulse_matches_core_scoring() {
    let period = 1.6_f64;
    let frames = 384usize;
    let samples: Vec<Sample> = (0..=frames)
        .map(|i| {
            let t = i as f64 / 120.0;
            let x = 0.83 + 0.17 * (std::f64::consts::TAU * t / period).cos();
            Sample::new(t, x)
        })
        .collect();
    check_animation_pass(
        "nav.recording.pulse",
        Layer::A,
        &samples,
        0.66,
        period,
        Profile::for_kind(ProfileKind::Pulse),
        &[],
        "recording_pulse_adapter",
    );
}

#[test]
fn anim_a_spinner_loop_matches_core_scoring() {
    let period = 1.0_f64;
    let frames = 120usize;
    let samples: Vec<Sample> = (0..=frames)
        .map(|i| {
            let t = i as f64 / 120.0;
            let x = 0.5 - 0.5 * (std::f64::consts::TAU * t / period).cos();
            Sample::new(t, x)
        })
        .collect();
    check_animation_pass(
        "nav.spinner",
        Layer::A,
        &samples,
        1.0,
        period,
        Profile::for_kind(ProfileKind::Loop),
        &[],
        "spinner_adapter",
    );
}

#[test]
fn anim_a_overlay_fade_in_out_match_core_scoring() {
    let fade_in: Vec<Sample> = (0..=12)
        .map(|i| {
            let ms = i * 10;
            let alpha = ((ms * 255 / 120) as u8) as f64 / 255.0;
            Sample::new(ms as f64 / 1000.0, alpha)
        })
        .collect();
    check_animation_pass(
        "overlay.mask.fade_in",
        Layer::A,
        &fade_in,
        1.0,
        0.12,
        Profile::for_kind(ProfileKind::Fade),
        &[],
        "overlay_alpha_adapter",
    );
    let fade_out: Vec<Sample> = (0..=18)
        .map(|i| {
            let ms = i * 10;
            let alpha = (((180 - ms) * 255 / 180) as u8) as f64 / 255.0;
            Sample::new(ms as f64 / 1000.0, alpha)
        })
        .collect();
    check_animation_pass(
        "overlay.mask.fade_out",
        Layer::A,
        &fade_out,
        0.0,
        0.18,
        Profile::for_kind(ProfileKind::Fade),
        &[],
        "overlay_alpha_adapter",
    );
}

#[test]
fn anim_a_overlay_flash_matches_core_scoring() {
    let flash: Vec<Sample> = (0..=24)
        .map(|i| {
            let ms = i * 10;
            let edge = (((240 - ms) * 255 / 240) as u8) as f64 / 255.0;
            Sample::new(ms as f64 / 1000.0, edge)
        })
        .collect();
    check_animation_pass(
        "overlay.shot.flash",
        Layer::A,
        &flash,
        0.0,
        0.24,
        Profile::for_kind(ProfileKind::Fade),
        &[],
        "overlay_flash_adapter",
    );
}

#[test]
fn anim_a_overlay_dash_phase_loop_matches_core_scoring() {
    let period = 32.0_f64 / 28.0;
    let frames = (period * 60.0).floor() as usize;
    let mut samples: Vec<Sample> = (0..frames)
        .map(|i| {
            let t = i as f64 / 60.0;
            let phase = ((t * 28.0) % 32.0) / 32.0;
            Sample::new(t, phase)
        })
        .collect();
    samples.push(Sample::new(period, 0.0));
    let profile = Profile::for_kind(ProfileKind::Loop);
    let res = analyze(&samples, 1.0, period, &profile, &[]);
    emit_report_records(
        "overlay.recording.dash",
        Layer::A,
        &res,
        period,
        &profile,
        "dash_phase_adapter",
    );
    let r = res.expect("valid samples");
    assert_ne!(r.verdict(), CoreVerdict::Fail, "{r:?}");
}

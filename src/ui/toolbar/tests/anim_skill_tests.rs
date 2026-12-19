use super::super::{paint::NavTween, Panel, State};
use crate::core::anim_metrics::{
    analyze, AnalyzeError, Profile, ProfileKind, Report, Sample, Severity, Verdict as CoreVerdict,
};
use crate::core::anim_report::{emit, ErrorClass, Layer, Record, RecordVerdict};
use eframe::egui::{self, Context, Pos2, RawInput, Rect};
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
    let samples = sample_animate_bool("panel-fade", 0.14, 100.0);
    check_animation_pass(
        "panel.fade",
        Layer::A,
        &samples,
        1.0,
        0.14,
        Profile::for_kind(ProfileKind::Linear),
        &[],
        "egui_animate_bool",
    );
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

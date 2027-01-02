use super::super::{paint::NavTween, setup, Panel, State};
use crate::core::clock::Snapshot;
use crate::settings::preferences::Preferences;
use crate::Mode;

const DT: f64 = 1.0 / 60.0;

fn sample_run(tween: &NavTween, start: f64, frames: usize) -> Vec<f32> {
    (0..=frames)
        .map(|i| tween.sample(start + i as f64 * DT))
        .collect()
}

#[test]
fn nav_tween_rises_and_falls_monotonically_within_duration() {
    for (from, to, duration) in [(538_f32, 124_f32, 0.22_f64), (124., 538., 0.25)] {
        let t = NavTween::retarget(from, to, 0., 0.);
        let frames = (duration / DT).ceil() as usize + 2;
        let xs = sample_run(&t, 0., frames);
        for pair in xs.windows(2) {
            let step = pair[1] - pair[0];
            if to > from {
                assert!(step >= -1e-4, "monotone rise {pair:?}");
            } else {
                assert!(step <= 1e-4, "monotone fall {pair:?}");
            }
        }
        let peak = xs
            .iter()
            .copied()
            .fold(from, |a, b| if to > from { a.max(b) } else { a.min(b) });
        assert!((peak - to).abs() <= 1e-3, "overshoot {peak} target {to}");
        assert!((xs.last().unwrap() - to).abs() <= 1e-3);
        let settle = xs
            .iter()
            .rposition(|x| (x - to).abs() > 0.005 * (to - from).abs())
            .map_or(0, |i| i + 1);
        let expected = (duration / DT).ceil() as usize;
        assert!(
            settle <= expected && settle + 4 >= expected,
            "settle {settle} expected {expected}"
        );
    }
}

#[test]
fn nav_tween_is_frame_rate_independent() {
    let t = NavTween::retarget(538., 124., 0., 0.);
    for ms in [16, 33, 50, 110, 180, 230] {
        let at = ms as f64 / 1000.;
        let a = t.sample(at);
        let b = t.sample(at);
        assert!((a - b).abs() <= 1e-4);
        let expected = 538.
            + (124. - 538.) * {
                let u = (at / crate::ui::toolbar::motion::BASE as f64).clamp(0., 1.);
                1. - (1. - u).powi(3)
            };
        assert!(
            (a as f64 - expected).abs() < 0.05,
            "ms={ms} {a} vs {expected}"
        );
    }
}

#[test]
fn nav_tween_small_delta_settles_without_overshoot() {
    for (from, to) in [(200_f32, 200.5_f32), (200.5, 200.)] {
        let t = NavTween::retarget(from, to, 0., 0.);
        let xs: Vec<f32> = (0..=20).map(|i| t.sample(i as f64 * DT)).collect();
        let min = xs.iter().copied().fold(from, f32::min);
        let max = xs.iter().copied().fold(from, f32::max);
        assert!(min >= to.min(from) - 1e-3, "undershoot {min}");
        assert!(max <= to.max(from) + 1e-3, "overshoot {max}");
        assert!((xs.last().unwrap() - to).abs() <= 1e-3);
    }
}

#[test]
fn nav_tween_same_direction_retarget_keeps_velocity() {
    let first = NavTween::retarget(538., 124., 0., 0.);
    let now = 0.06;
    let x = first.sample(now);
    let v = first.velocity(now);
    assert!(v < -100.);
    let second = NavTween::retarget(x, 40., now, v);
    assert!((second.sample(now) - x).abs() < 1e-4);
    let eps = 1e-4;
    let v2 = (second.sample(now + eps) - second.sample(now)) as f64 / eps;
    assert!(
        ((v2 as f32) - v).abs() < v.abs() * 0.05,
        "velocity before {v} after {v2}"
    );
    let xs = sample_run(&second, now, 30);
    assert!(xs.windows(2).all(|p| p[1] <= p[0] + 1e-4));
    assert!(xs.iter().all(|&x| x >= 40. - 1e-3));
    assert!((xs.last().unwrap() - 40.).abs() <= 1e-3);
}

#[test]
fn nav_tween_reversal_is_continuous_without_target_overshoot_or_wobble() {
    let first = NavTween::retarget(538., 124., 0., 0.);
    let now = 0.11;
    let x = first.sample(now);
    let v = first.velocity(now);
    assert!(v < -500.);
    let second = NavTween::retarget(x, 538., now, v);
    assert!((second.sample(now) - x).abs() < 1e-4);
    let xs = sample_run(&second, now, 20);
    assert!(xs.iter().all(|&p| p <= 538. + 1e-3), "target overshoot");
    assert!(
        xs.windows(2).all(|p| p[1] >= p[0] - 1e-4),
        "no wobble or kickback"
    );
    let mut reversals = 0;
    for pair in xs.windows(2) {
        let d0 = pair[1] - pair[0];
        if d0 < -1e-4 {
            reversals += 1;
        }
    }
    assert_eq!(reversals, 0);
    let settle = xs
        .iter()
        .rposition(|&p| (p - 538.).abs() > 0.005 * (538. - x))
        .map_or(0, |i| i + 1);
    assert!(settle <= (crate::ui::toolbar::motion::BASE as f64 / DT).ceil() as usize + 1);
    assert!((xs.last().unwrap() - 538.).abs() <= 1e-3);
}

#[test]
fn nav_tween_reversal_at_frame_boundary_does_not_jump() {
    let first = NavTween::retarget(442., 538., 0., 0.);
    let frames = 12;
    let mut prev = first.sample(0.);
    let mut t = first;
    let mut start = 0.;
    for i in 1..=frames {
        let now = i as f64 * DT;
        let x = t.sample(now);
        if i == 6 {
            let next = NavTween::retarget(x, 442., now, t.velocity(now));
            t = next;
            start = now;
            let after = t.sample(now);
            assert!((after - x).abs() <= 1e-4, "position jump on reversal");
        } else if i > 6 {
            assert!((x - prev).abs() < 12.0, "frame step spike at {i}");
        }
        prev = if i >= 6 { t.sample(now) } else { x };
        let _ = start;
    }
    let end = t.sample(6. * DT + 0.26);
    assert!((end - 442.).abs() < 0.5, "end {end}");
}

use eframe::egui::{self, Context, Pos2, RawInput, Rect};

fn run_dimensions(ctx: &Context, time: f64, state: &mut State) -> f32 {
    let mut w = 0.;
    let _ = ctx.run(
        RawInput {
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(850., 480.))),
            ..Default::default()
        },
        |ctx| {
            w = state.dimensions(ctx, 850.).0;
        },
    );
    w
}

#[test]
fn reset_animation_snaps_nav_tween_so_hidden_motion_stops() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.mode = Mode::Video;
    s.panel = Panel::Scope;
    s.selecting = false;
    s.narrow = false;
    assert!((run_dimensions(&ctx, 0., &mut s) - 538.).abs() < 0.1);
    s.mode = Mode::Photo;
    assert!((run_dimensions(&ctx, 0.01, &mut s) - 538.).abs() < 0.1);
    let mid = run_dimensions(&ctx, 0.12, &mut s);
    assert!(mid > 442.5 && mid < 538., "mid {mid}");
    crate::ui::toolbar::reset_animation(&ctx);
    let snapped = run_dimensions(&ctx, 0.12, &mut s);
    assert!((snapped - 442.).abs() < 0.1, "snapped {snapped}");
}

#[test]
fn nav_tween_continuous_retarget_sequence_stays_bounded() {
    let targets = [538., 442., 538., 124., 538., 442., 124., 538.];
    let mut tween = NavTween::settled(442., 0.);
    let mut index = 0;
    let mut previous = 442.;
    for frame in 0..240 {
        let now = frame as f64 * DT;
        if frame % 3 == 0 && index + 1 < targets.len() {
            index += 1;
            let x = tween.sample(now);
            let v = tween.velocity(now);
            tween = NavTween::retarget(x, targets[index], now, v);
        }
        let x = tween.sample(now);
        assert!(
            (124. - 0.5..=538. + 0.5).contains(&x),
            "out of envelope {x} frame {frame}"
        );
        if frame > 0 {
            assert!(
                (x - previous).abs() < 70.,
                "step spike frame {frame}: {previous}->{x}"
            );
        }
        previous = x;
    }
    let end = tween.sample(239. * DT + 0.3);
    assert!((end - 538.).abs() < 0.1, "end {end}");
    assert!(tween.velocity(239. * DT + 0.3).abs() < 1e-3);
}

#[test]
fn nav_panel_anchor_stays_within_width_through_tween() {
    let mut s = State {
        narrow: false,
        ..Default::default()
    };
    for panel in [
        Panel::Scope,
        Panel::Settings,
        Panel::FolderMenu,
        Panel::More,
    ] {
        s.panel = panel;
        for width in [124., 150., 212., 330., 398., 442., 490., 538.] {
            let anchor = s.panel_anchor(width);
            assert!(
                (0.0..=width).contains(&anchor),
                "panel {panel:?} width {width} anchor {anchor}"
            );
        }
        if panel == Panel::Scope {
            assert!((s.panel_anchor(330.) - 224.).abs() < 0.01);
            assert!((s.panel_anchor(500.) - 224.).abs() < 0.01);
        }
    }
}

#[test]
fn fold_delay_tracks_three_second_idle_deadline() {
    let prefs = Preferences {
        auto_fold: true,
        ..Default::default()
    };
    let mut state = State {
        selecting: false,
        mode: Mode::Video,
        status: Some(Snapshot {
            elapsed: std::time::Duration::from_secs(2),
            paused: false,
            stopped: false,
            stage: Default::default(),
        }),
        ..State::idle(prefs)
    };
    state.update_fold(10.0, false);
    let delay = state.fold_delay(11.0).unwrap();
    assert!((delay.as_secs_f64() - 2.0).abs() < 0.001);
    state.update_fold(13.0, false);
    assert!(state.folded);
    assert!(state.fold_delay(13.0).is_none());
}

#[test]
fn enter_fresh_cache_keeps_alpha_at_one_on_next_frame() {
    let ctx = Context::default();
    let id = egui::Id::new("enter.test");
    // Frame đầu (fresh): hiển thị 100%.
    let first = super::super::motion::enter(&ctx, id, 1, false);
    assert!((first - 1.).abs() < 0.001, "first {first}");
    // Frame kế (cùng key, tiến độ đã chạy hết): vẫn 100%, không tụt về ~0.
    let second = super::super::motion::enter(&ctx, id, 1, false);
    assert!((second - 1.).abs() < 0.001, "second {second}");
}

#[test]
fn enter_key_change_restarts_fade_from_zero() {
    let ctx = Context::default();
    let id = egui::Id::new("enter.test.key");
    let first = super::super::motion::enter(&ctx, id, 1, false);
    assert!((first - 1.).abs() < 0.001);
    // Đổi key là chuyển nội dung chủ ý: fade-in lại từ 0.
    let next = super::super::motion::enter(&ctx, id, 2, false);
    assert!(next < 0.2, "next {next}");
}

#[test]
fn enter_instant_returns_one_immediately() {
    let ctx = Context::default();
    let id = egui::Id::new("enter.test.instant");
    let value = super::super::motion::enter(&ctx, id, 1, true);
    assert!((value - 1.).abs() < 0.001);
}

#[test]
fn recording_row_change_retargets_width_without_snapping_or_reset() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.mode = Mode::Video;
    s.panel = Panel::None;
    s.selecting = false;
    s.narrow = false;
    let idle_w = run_dimensions(&ctx, 0., &mut s);
    // Bắt đầu quay: width phải chuyển tiếp mượt, không nhảy thẳng đích.
    s.status = Some(Snapshot {
        elapsed: std::time::Duration::from_secs(1),
        paused: false,
        stopped: false,
        stage: Default::default(),
    });
    let early = run_dimensions(&ctx, 0.01, &mut s);
    // Frame retarget đầu trả đúng vị trí cũ (liên tục); sample giữa tween.
    let early = run_dimensions(&ctx, 0.09, &mut s);
    let settled = run_dimensions(&ctx, 1.0, &mut s);
    assert_ne!(idle_w, settled, "recording width must differ from idle");
    let (lo, hi) = if settled > idle_w {
        (idle_w, settled)
    } else {
        (settled, idle_w)
    };
    assert!(
        early > lo + 0.5 && early < hi - 0.5,
        "early {early} must be mid-transition between {lo} and {hi}"
    );
    // Dừng quay giữa chừng tween: vẫn retarget liên tục.
    s.status = None;
    let back = run_dimensions(&ctx, 1.06, &mut s);
    let delta = (back - settled).abs();
    assert!(
        delta < (idle_w - settled).abs().max(1.) * 0.5,
        "stop mid-tween jumped: settled {settled} back {back}"
    );
}

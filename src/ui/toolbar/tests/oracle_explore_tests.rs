use super::super::{
    motion::{self, NavTween, BASE},
    render, setup, Command, Event, FullOutput, Modifiers, Panel, Pos2, RawInput, State, HEIGHT,
};
use super::find_text;
use crate::core::anim_metrics::{ProfileKind, Sample};
use crate::core::oracle::{
    diff_hashes, evaluate_motion, overlap_pairs, rendered_frame_hash, save_failure_evidence,
    shrink_sequence, Rng,
};
use crate::settings::preferences::MotionLevel;
use crate::Mode;
use eframe::egui::{vec2, Key, PointerButton, Rect};
use std::panic::{catch_unwind, AssertUnwindSafe};

const DT: f64 = 1.0 / 60.0;
const LIMIT: f32 = 850.0;

fn full_motion_state() -> State {
    let mut s = State::default();
    s.prefs.motion = MotionLevel::Full;
    s.prefs.reduce_motion = false;
    s.prefs.effects.nav = true;
    s.prefs.effects.buttons = true;
    s.prefs.effects.menus = true;
    s.prefs.effects.toast = true;
    s
}

fn render_timed(
    ctx: &eframe::egui::Context,
    s: &mut State,
    t: f64,
    events: Vec<Event>,
) -> Result<(FullOutput, Option<Command>, u64), String> {
    let mut action = None;
    let mut dim_err = None;
    let out = ctx.run(
        RawInput {
            time: Some(t),
            predicted_dt: DT as f32,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(LIMIT, 900.))),
            events,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = s.dimensions(ctx, LIMIT);
            if !w.is_finite() || w <= 0. || !h.is_finite() || h < 0. {
                dim_err = Some(format!("invalid dimensions w={w} h={h}"));
            }
            let pw = s.panel_width();
            let panel_rect = (h > 0.).then(|| Rect::from_min_size(Pos2::new(0., 60.), vec2(pw, h)));
            action = render(
                s,
                ctx,
                Rect::from_min_size(Pos2::ZERO, vec2(w, HEIGHT)),
                panel_rect,
            );
        },
    );
    if let Some(err) = dim_err {
        return Err(err);
    }
    let (hash, verts) = rendered_frame_hash(&out, ctx)?;
    if verts > 500_000 {
        return Err(format!(
            "render vertex explosion: {verts} vertices in one frame"
        ));
    }
    Ok((out, action, hash))
}

#[test]
fn frame_diff_selftest_catches_zero_diff_stall_and_no_settle() {
    // Positive reference curve: clean cubic_out over 0.22s at 60Hz.
    let clean: Vec<Sample> = (0..=40)
        .map(|i| {
            let u = (i as f64 * DT / BASE as f64).min(1.0);
            Sample::new(i as f64 * DT, 1.0 - (1.0 - u).powi(3))
        })
        .collect();
    let ok = evaluate_motion(&clean, 1.0, BASE as f64, ProfileKind::Fade)
        .expect("clean cubic_out curve must pass motion oracle");
    assert!(ok.settle_elapsed <= BASE as f64);
    assert!(ok.max_active_frozen_run <= 1, "clean curve stalls: {ok:?}");

    // Mutation 1: animation frozen at start -> no_settle + zero rendered frame diff.
    let frozen: Vec<Sample> = (0..=30).map(|i| Sample::new(i as f64 * DT, 0.0)).collect();
    assert!(
        evaluate_motion(&frozen, 1.0, BASE as f64, ProfileKind::Fade).is_err(),
        "frozen animation phai bi oracle bat"
    );
    let frozen_diff = diff_hashes(&vec![123_u64; 20]);
    assert_eq!(frozen_diff.changed_pairs, 0);
    assert_eq!(frozen_diff.max_frozen_run, 19);

    // Mutation 2: moves 3 frames, stalls 8 frames, then jumps to target.
    let mut stall = Vec::new();
    for i in 0..=35 {
        let u = (i as f64 * DT / BASE as f64).min(1.0);
        let mut x = 1.0 - (1.0 - u).powi(3);
        if (3..11).contains(&i) {
            x = stall.last().copied().unwrap_or(0.05);
        } else if i >= 11 {
            x = 1.0;
        }
        stall.push(x);
    }
    let samples: Vec<Sample> = stall
        .iter()
        .enumerate()
        .map(|(i, x)| Sample::new(i as f64 * DT, *x))
        .collect();
    let eval = evaluate_motion(&samples, 1.0, BASE as f64, ProfileKind::Fade);
    assert!(
        eval.is_err(),
        "freeze-then-jump curve must fail discontinuity/settle: {eval:?}"
    );

    // Mutation 3: oscillates without settling.
    let osc: Vec<Sample> = (0..=40)
        .map(|i| Sample::new(i as f64 * DT, 0.5 + 0.3 * (i as f64 * 0.9).sin()))
        .collect();
    assert!(
        evaluate_motion(&osc, 1.0, BASE as f64, ProfileKind::Fade).is_err(),
        "oscillating non-settling animation must fail"
    );
}

fn render_panel_frame(ctx: &eframe::egui::Context, s: &mut State, time: f64) -> (u64, f64) {
    let mut value = 0.0f32;
    let out = ctx.run(
        RawInput {
            time: Some(time),
            predicted_dt: DT as f32,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(LIMIT, 900.))),
            ..Default::default()
        },
        |ctx| {
            let (w, h) = s.dimensions(ctx, LIMIT);
            let pw = s.panel_width();
            let panel_rect = (h > 0.).then(|| Rect::from_min_size(Pos2::new(0., 60.), vec2(pw, h)));
            let _ = render(
                s,
                ctx,
                Rect::from_min_size(Pos2::ZERO, vec2(w, HEIGHT)),
                panel_rect,
            );
            // Read the exact tween driving panel paint (`panel.tween`) at this frame time.
            value = super::super::paint::animated_panel(ctx, s.panel != Panel::None, false);
        },
    );
    let (hash, _) = rendered_frame_hash(&out, ctx).expect("panel frame hash");
    (hash, value as f64)
}

#[test]
fn rendered_panel_open_has_real_frame_diff_and_settles_in_spec() {
    let ctx = eframe::egui::Context::default();
    setup(&ctx);
    let mut s = full_motion_state();
    let mut t = 0.0;
    for _ in 0..15 {
        render_panel_frame(&ctx, &mut s, t);
        t += DT;
    }
    s.panel = Panel::More;
    let t_start = t;
    let mut hashes = Vec::new();
    let mut samples = Vec::new();
    for i in 0..40 {
        let (hash, v) = render_panel_frame(&ctx, &mut s, t);
        hashes.push(hash);
        if i <= 30 {
            samples.push(Sample::new(t - t_start, v));
        }
        t += DT;
    }
    let summary = evaluate_motion(&samples, 1.0, BASE as f64, ProfileKind::Fade).unwrap_or_else(
        |err| {
            let path = save_failure_evidence(
                "panel-open-motion",
                1,
                &serde_json::json!({ "reason": err, "samples": samples.iter().map(|s| (s.t, s.x)).collect::<Vec<_>>() }),
            );
            panic!(
                "panel open motion oracle FAIL: {err} evidence={}",
                path.display()
            )
        },
    );
    assert!(summary.settle_elapsed <= BASE as f64);
    let active_diff = diff_hashes(&hashes[..=9]);
    assert!(
        active_diff.changed_pairs >= 6,
        "early motion window should render distinct frames: {active_diff:?}"
    );
    assert!(
        active_diff.max_frozen_run <= 2,
        "animation stalls mid-flight (zero-diff run): {active_diff:?}"
    );
    let tail_diff = diff_hashes(&hashes[hashes.len() - 6..]);
    assert_eq!(
        tail_diff.changed_pairs, 0,
        "settled panel must stop changing frames: {tail_diff:?}"
    );
}

#[test]
fn continuous_retargets_stay_smooth_and_settle_with_seed_shrink() {
    fn simulate(toggle_frames: &[u32]) -> Result<(), String> {
        let mut toggles: Vec<u32> = toggle_frames.to_vec();
        toggles.sort_unstable();
        toggles.dedup();
        let mut target = 1.0f32;
        let mut tw = NavTween::settled(target, 0.0);
        let mut cur = target;
        let mut prev = cur;
        let mut xs = Vec::new();
        for f in 0..110u32 {
            let t = f as f64 * DT;
            if toggles.binary_search(&f).is_ok() {
                target = 1.0 - target;
                tw = NavTween::retarget(cur, target, t, tw.velocity(t));
            }
            cur = tw.sample(t);
            if f > 0 && (cur - prev).abs() > 0.35 {
                return Err(format!(
                    "jump cut at frame {f}: step={} prev={prev} cur={cur}",
                    (cur - prev).abs()
                ));
            }
            if cur < -0.02 || cur > 1.02 {
                return Err(format!("overshoot out of range at frame {f}: {cur}"));
            }
            xs.push(cur as f64);
            prev = cur;
        }
        let final_x = *xs.last().unwrap();
        if (final_x - target as f64).abs() > 0.005 {
            return Err(format!(
                "did not settle to target {target}: final={final_x}"
            ));
        }
        let tail = &xs[xs.len() - 8..];
        if tail.iter().any(|x| (x - final_x).abs() > 1e-5) {
            return Err(format!("tail still moving after settle window: {tail:?}"));
        }
        Ok(())
    }

    for seed in 1..=20u64 {
        let mut rng = Rng::new(seed);
        let mut toggles = Vec::new();
        for f in 0..60u32 {
            if rng.chance(14) {
                toggles.push(f);
            }
        }
        let run = |cand: &[u32]| simulate(cand);
        if let Err(first) = run(&toggles) {
            let minimal = shrink_sequence(&toggles, 120, &mut |c| run(c).is_err());
            let minimal_reason = run(&minimal).unwrap_err();
            let path = save_failure_evidence(
                "nav-retarget-continuity",
                seed,
                &serde_json::json!({
                    "seed": seed,
                    "toggle_frames": toggles,
                    "minimal_toggle_frames": minimal,
                    "reason": first,
                }),
            );
            panic!(
                "ORACLE frame_diff retarget FAIL seed={seed} reason={minimal_reason} minimal_frames={minimal:?} evidence={}",
                path.display()
            );
        }
    }
}

include!("oracle_explore_tests.rsinc");
#[test]

include!("oracle_explore_tests.rsinc");

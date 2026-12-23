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

#[test]
fn button_hover_press_and_release_match_oracle_without_duplicate_commands() {
    let ctx = eframe::egui::Context::default();
    setup(&ctx);
    let mut s = full_motion_state();
    let mut t = 0.0;
    for _ in 0..25 {
        render_timed(&ctx, &mut s, t, vec![]).unwrap();
        t += DT;
    }
    let w = s.dimensions(&ctx, LIMIT).0;
    let close_pos = Pos2::new(w - 23., HEIGHT / 2.);
    let away_pos = Pos2::new(LIMIT - 8., HEIGHT + 40.);

    // Baseline with pointer away.
    let mut idle_hash = 0;
    for _ in 0..12 {
        let (_, cmd, h) =
            render_timed(&ctx, &mut s, t, vec![Event::PointerMoved(away_pos)]).unwrap();
        assert!(cmd.is_none());
        idle_hash = h;
        t += DT;
    }

    // Hover onto close button: never emits Command, changes rendered visual.
    let mut hover_hash = 0;
    for i in 0..5 {
        let events = if i == 0 {
            vec![Event::PointerMoved(close_pos)]
        } else {
            vec![]
        };
        let (_, cmd, h) = render_timed(&ctx, &mut s, t, events).unwrap();
        assert!(cmd.is_none(), "hover phai khong phat Command");
        hover_hash = h;
        t += DT;
    }
    assert_ne!(
        hover_hash, idle_hash,
        "hover button phai co phan hoi visual"
    );

    // Press down on close button: visual changes, no Command until release.
    let (_, cmd_down, press_hash) = render_timed(
        &ctx,
        &mut s,
        t,
        vec![Event::PointerButton {
            pos: close_pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    )
    .unwrap();
    assert!(
        cmd_down.is_none(),
        "command chi phat khi nha chuot trong nut"
    );
    assert_ne!(
        press_hash, hover_hash,
        "press button phai co phan hoi visual"
    );
    t += DT;

    // Release inside: exactly one Command::Close, no repeats on following idle frames.
    let (_, cmd_up, _) = render_timed(
        &ctx,
        &mut s,
        t,
        vec![Event::PointerButton {
            pos: close_pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    )
    .unwrap();
    assert!(
        matches!(cmd_up, Some(Command::Close)),
        "nha trong nut Close phai phat dung Command::Close"
    );
    t += DT;
    for _ in 0..5 {
        let (_, cmd, _) = render_timed(&ctx, &mut s, t, vec![]).unwrap();
        assert!(
            cmd.is_none(),
            "khong duoc lap Command o cac frame sau click"
        );
        t += DT;
    }

    // Fresh context: press close, drag far outside, release -> must not click.
    let ctx2 = eframe::egui::Context::default();
    setup(&ctx2);
    let mut s2 = full_motion_state();
    let mut t2 = 0.0;
    for _ in 0..25 {
        render_timed(&ctx2, &mut s2, t2, vec![]).unwrap();
        t2 += DT;
    }
    render_timed(&ctx2, &mut s2, t2, vec![Event::PointerMoved(close_pos)]).unwrap();
    t2 += DT;
    render_timed(
        &ctx2,
        &mut s2,
        t2,
        vec![Event::PointerButton {
            pos: close_pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    )
    .unwrap();
    t2 += DT;
    render_timed(&ctx2, &mut s2, t2, vec![Event::PointerMoved(away_pos)]).unwrap();
    t2 += DT;
    let (_, cmd_out, _) = render_timed(
        &ctx2,
        &mut s2,
        t2,
        vec![Event::PointerButton {
            pos: away_pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    )
    .unwrap();
    assert!(
        cmd_out.is_none(),
        "keo ra ngoai nut roi nha khong duoc phat Command"
    );
}

#[test]
fn static_nav_tab_labels_do_not_overlap_and_stay_inside_bar() {
    let ctx = eframe::egui::Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.motion = MotionLevel::Off;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Photo;
    for i in 0..4 {
        render_timed(&ctx, &mut s, i as f64 * DT, vec![]).unwrap();
    }
    let (out, _, _) = render_timed(&ctx, &mut s, 10.0, vec![]).unwrap();
    let r_photo = find_text(&out, "Ảnh").expect("label Anh rendered");
    let r_video = find_text(&out, "Video").expect("label Video rendered");
    assert!(
        overlap_pairs(&[r_photo, r_video]).is_empty(),
        "tab labels overlap"
    );
    let w = s.dimensions(&ctx, LIMIT).0;
    let bar = Rect::from_min_max(Pos2::ZERO, Pos2::new(w, HEIGHT));
    assert!(bar.contains_rect(r_photo) && bar.contains_rect(r_video));
}

#[derive(Clone, Debug)]
enum UiAction {
    Move(f32, f32),
    Button { pressed: bool },
    Wheel(f32),
    KeyDown(Key),
    KeyUp(Key),
    OpenPanel(Panel),
    ToggleFolded,
    SetNarrow(bool),
    ToggleMode,
    ToggleReduceMotion,
}

fn run_ui_sequence(actions: &[UiAction], full_motion: bool) -> Result<(), String> {
    let ctx = eframe::egui::Context::default();
    setup(&ctx);
    let mut s = State::default();
    if full_motion {
        s.prefs = full_motion_state().prefs;
    } else {
        s.prefs.motion = MotionLevel::Off;
        s.prefs.reduce_motion = true;
    }
    let mut pointer = Pos2::new(120., 24.);
    let mut t = 0.0;
    for (idx, act) in actions.iter().enumerate() {
        let events = match act {
            UiAction::Move(x, y) => {
                pointer = Pos2::new(*x, *y);
                vec![Event::PointerMoved(pointer)]
            }
            UiAction::Button { pressed } => vec![Event::PointerButton {
                pos: pointer,
                button: PointerButton::Primary,
                pressed: *pressed,
                modifiers: Modifiers::NONE,
            }],
            UiAction::Wheel(dy) => vec![Event::MouseWheel {
                unit: eframe::egui::MouseWheelUnit::Point,
                delta: vec2(0., *dy),
                modifiers: Modifiers::NONE,
            }],
            UiAction::KeyDown(key) => vec![Event::Key {
                key: *key,
                physical_key: Some(*key),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            UiAction::KeyUp(key) => vec![Event::Key {
                key: *key,
                physical_key: Some(*key),
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            UiAction::OpenPanel(p) => {
                s.panel = *p;
                s.scope_sub = None;
                Vec::new()
            }
            UiAction::ToggleFolded => {
                s.folded = !s.folded;
                Vec::new()
            }
            UiAction::SetNarrow(v) => {
                s.narrow = *v;
                Vec::new()
            }
            UiAction::ToggleMode => {
                s.mode = if s.mode == Mode::Photo {
                    Mode::Video
                } else {
                    Mode::Photo
                };
                Vec::new()
            }
            UiAction::ToggleReduceMotion => {
                s.prefs.reduce_motion = !s.prefs.reduce_motion;
                Vec::new()
            }
        };
        render_timed(&ctx, &mut s, t, events)
            .map_err(|e| format!("ui action step {idx} ({act:?}): {e}"))?;
        t += DT;
    }
    Ok(())
}

#[test]
fn autonomous_ui_event_sequences_respect_oracles_and_shrink_on_failure() {
    let panels = [
        Panel::None,
        Panel::More,
        Panel::Settings,
        Panel::Audio,
        Panel::Quit,
        Panel::Folders,
        Panel::Scope,
    ];
    let keys = [
        Key::Escape,
        Key::Enter,
        Key::Tab,
        Key::Space,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::Num1,
        Key::Num2,
        Key::F2,
        Key::F3,
        Key::Delete,
    ];
    for seed in 1..=24u64 {
        let full_motion = seed % 2 == 0;
        let mut rng = Rng::new(seed.wrapping_add(0x9E37));
        let actions: Vec<UiAction> = (0..48)
            .map(|_| match rng.below(12) {
                0..=2 => {
                    UiAction::Move(rng.below(1000) as f32 - 60.0, rng.below(760) as f32 - 40.0)
                }
                3 => UiAction::Button { pressed: true },
                4 => UiAction::Button { pressed: false },
                5 => UiAction::Wheel((rng.below(7) as f32 - 3.0) * 120.0),
                6 => UiAction::KeyDown(keys[rng.below(keys.len())]),
                7 => UiAction::KeyUp(keys[rng.below(keys.len())]),
                8 | 9 => UiAction::OpenPanel(panels[rng.below(panels.len())]),
                10 => match rng.below(4) {
                    0 => UiAction::ToggleFolded,
                    1 => UiAction::SetNarrow(rng.chance(50)),
                    2 => UiAction::ToggleMode,
                    _ => UiAction::ToggleReduceMotion,
                },
                _ => UiAction::OpenPanel(Panel::None),
            })
            .collect();
        let eval = |cand: &[UiAction]| match catch_unwind(AssertUnwindSafe(|| {
            run_ui_sequence(cand, full_motion)
        })) {
            Ok(res) => res,
            Err(_) => Err("panic during UI render/input sequence".into()),
        };
        if let Err(first) = eval(&actions) {
            let minimal = shrink_sequence(&actions, 80, &mut |c| eval(c).is_err());
            let repro = (0..3).filter(|_| eval(&minimal).is_err()).count();
            let classification = if repro == 3 { "xac_nhan" } else { "nghi_ngo" };
            let minimal_dbg = format!("{minimal:?}");
            let path = save_failure_evidence(
                "ui-explore",
                seed,
                &serde_json::json!({
                    "seed": seed,
                    "full_motion": full_motion,
                    "classification": classification,
                    "repro_of_3": repro,
                    "first_reason": first,
                    "minimal_sequence": minimal_dbg,
                }),
            );
            panic!(
                "ORACLE ui-explore FAIL [{classification}] seed={seed} repro={repro}/3\nreason={first}\nminimal={minimal_dbg}\nevidence={}",
                path.display()
            );
        }
    }
}

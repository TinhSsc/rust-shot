use super::perf_tests::{frame_once, stats};
use crate::settings::preferences::Preferences;
use crate::ui::toolbar::{self, Panel, State};
use crate::Mode;
use eframe::egui::{self, Context, Event, Modifiers, PointerButton, RawInput, Rect};
use std::time::Instant;

const WARMUP_FRAMES: usize = 60;
const CLICK_ITERATIONS: usize = 50;
const MOVE_SAMPLES: usize = 50;

fn base_state() -> State {
    State {
        shortcuts_page: Some(crate::features::shortcuts::adapter::page),
        export_page: Some(crate::features::export::adapter::page),
        ..State::idle(Preferences::default())
    }
}
fn bench_transition(
    name: &str,
    samples: usize,
    runs: usize,
    setup: impl Fn(&mut State),
    mut step: impl FnMut(&mut State, usize),
) {
    let mut all = Vec::with_capacity(samples * runs);
    let mut max_shapes = 0usize;
    for _ in 0..runs {
        let ctx = Context::default();
        toolbar::setup(&ctx);
        let mut state = base_state();
        setup(&mut state);
        let mut time = 0.0;
        for _ in 0..WARMUP_FRAMES {
            let _ = frame_once(&ctx, &mut state, time, (850., 480.));
            time += 1. / 60.;
        }
        for i in 0..samples {
            step(&mut state, i);
            let (ms, shapes, _) = frame_once(&ctx, &mut state, time, (850., 480.));
            all.push(ms);
            max_shapes = max_shapes.max(shapes);
            time += 1. / 60.;
        }
    }
    let count = all.len();
    let (p50, p95, p99, max) = stats(all);
    println!(
        "PERF anim {name} scope=component samples={samples} runs={runs} total_samples={count} warmup_frames={WARMUP_FRAMES} p50_ms={p50:.3} p95_ms={p95:.3} p99_ms={p99:.3} max_ms={max:.3} max_shapes={max_shapes}"
    );
}
fn pointer_button(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn input_frame(ctx: &Context, state: &mut State, time: f64, events: Vec<Event>) -> (f64, usize) {
    let start = Instant::now();
    let out = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::pos2(0., 0.),
                egui::vec2(850., 480.),
            )),
            time: Some(time),
            predicted_dt: 1. / 60.,
            events,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = state.dimensions(ctx, 850.);
            let nav = Rect::from_min_size(egui::pos2(0., 0.), egui::vec2(w, toolbar::HEIGHT));
            let panel = (h > 0.).then(|| {
                Rect::from_min_size(egui::pos2(0., 60.), egui::vec2(state.panel_width(), h))
            });
            let _ = toolbar::render(state, ctx, nav, panel);
        },
    );
    (start.elapsed().as_secs_f64() * 1000.0, out.shapes.len())
}
fn bench_click_toggle(ctx: &Context, state: &mut State, time: &mut f64) -> (Vec<f64>, usize) {
    let video_pos = egui::pos2(140., 26.);
    let photo_pos = egui::pos2(54., 26.);
    let mut times = Vec::with_capacity(CLICK_ITERATIONS * 4);
    let mut toggles = 0usize;
    for i in 0..CLICK_ITERATIONS {
        let pos = if i % 2 == 0 { video_pos } else { photo_pos };
        let before = state.mode;
        times.push(input_frame(ctx, state, *time, vec![]).0);
        *time += 1. / 60.;
        times.push(input_frame(ctx, state, *time, vec![Event::PointerMoved(pos)]).0);
        *time += 1. / 60.;
        times.push(input_frame(ctx, state, *time, vec![pointer_button(pos, true)]).0);
        *time += 1. / 60.;
        times.push(input_frame(ctx, state, *time, vec![pointer_button(pos, false)]).0);
        *time += 1. / 60.;
        if state.mode != before {
            toggles += 1;
        }
    }
    (times, toggles)
}
fn bench_input_component() {
    let ctx = Context::default();
    toolbar::setup(&ctx);
    let mut state = base_state();
    let mut time = 0.0;
    for _ in 0..30 {
        let _ = frame_once(&ctx, &mut state, time, (850., 480.));
        time += 1. / 60.;
    }
    let (times, toggles) = bench_click_toggle(&ctx, &mut state, &mut time);
    let count = times.len();
    let (p50, p95, p99, max) = stats(times);
    println!(
        "PERF input_component click_photo_video scope=component kind=headless_component clicks={CLICK_ITERATIONS} toggles={toggles} samples={count} p50_ms={p50:.3} p95_ms={p95:.3} p99_ms={p99:.3} max_ms={max:.3}"
    );
    let mut moves = Vec::with_capacity(MOVE_SAMPLES);
    for _ in 0..MOVE_SAMPLES {
        let events: Vec<Event> = (0..120)
            .map(|i| Event::PointerMoved(egui::pos2(20. + i as f32 * 5., 26.)))
            .collect();
        let (ms, _) = input_frame(&ctx, &mut state, time, events);
        time += 1. / 60.;
        moves.push(ms);
    }
    let count = moves.len();
    let (p50, p95, p99, max) = stats(moves);
    println!(
        "PERF input_component coalesced_120_moves scope=component kind=headless_component moves_per_frame=120 samples={count} p50_ms={p50:.3} p95_ms={p95:.3} p99_ms={p99:.3} max_ms={max:.3}"
    );
}
fn bench_nav_cases(samples: usize, runs: usize) {
    bench_transition(
        "nav_expand_collapse",
        samples,
        runs,
        |s| {
            s.selecting = false;
            s.folded = false;
        },
        |s, i| {
            if i % 30 == 0 {
                s.folded = !s.folded;
            }
        },
    );
    bench_transition(
        "photo_video_switch",
        samples,
        runs,
        |s| {
            s.mode = Mode::Photo;
        },
        |s, i| {
            if i % 30 == 0 {
                s.mode = if s.mode == Mode::Photo {
                    Mode::Video
                } else {
                    Mode::Photo
                };
            }
        },
    );
    bench_transition(
        "nav_reverse",
        samples,
        runs,
        |s| {
            s.selecting = false;
            s.folded = false;
        },
        |s, i| {
            if i % 6 == 0 {
                s.folded = !s.folded;
            }
        },
    );
}
fn bench_panel_flash_cases(samples: usize, runs: usize) {
    bench_transition(
        "panel_open_close",
        samples,
        runs,
        |s| {
            s.selecting = false;
            s.panel = Panel::None;
        },
        |s, i| {
            if i % 30 == 0 {
                s.panel = if s.panel == Panel::None {
                    Panel::Settings
                } else {
                    Panel::None
                };
            }
        },
    );
    bench_transition(
        "flash_stroke",
        samples,
        runs,
        |_| {},
        |s, i| {
            if i % 24 == 0 {
                s.flash = Some(Instant::now());
            }
        },
    );
}
fn bench_combined_stress(samples: usize, runs: usize) {
    bench_transition(
        "combined_stress",
        samples,
        runs,
        |s| {
            s.mode = Mode::Photo;
            s.selecting = false;
        },
        |s, i| {
            if i % 12 == 0 {
                s.mode = if s.mode == Mode::Photo {
                    Mode::Video
                } else {
                    Mode::Photo
                };
            }
            if i % 15 == 5 {
                s.folded = !s.folded;
            }
            if i % 40 == 10 {
                s.panel = if s.panel == Panel::None {
                    Panel::Settings
                } else {
                    Panel::None
                };
            }
        },
    );
}
#[test]
fn perf_animation_acceptance() {
    if std::env::var_os("RUST_SHOT_PERF").is_none() {
        return;
    }
    let samples = 300;
    let runs = 3;
    bench_nav_cases(samples, runs);
    bench_panel_flash_cases(samples, runs);
    bench_combined_stress(samples, runs);
    bench_input_component();
}

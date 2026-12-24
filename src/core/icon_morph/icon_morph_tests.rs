use super::{sample, shape, span};
use crate::core::icons::Icon;
use eframe::egui::{self, pos2, Color32, Context, Id, RawInput};

fn all_icons() -> Vec<Icon> {
    use Icon::*;
    vec![
        Warning,
        More,
        Camera,
        Video,
        Maximize,
        Folder,
        Settings,
        Close,
        Reset,
        Play,
        Pause,
        Stop,
        Sliders,
        Keyboard,
        Bell,
        ChevronRight,
        ChevronLeft,
        ChevronDown,
        ChevronUp,
        ArrowLeft,
        Check,
        Window,
        Monitor,
        Monitors,
        Loader,
        Mic,
        Volume,
        History,
        Download,
        Info,
        BrandYouTube,
        BrandTikTok,
        BrandInstagram,
        BrandFacebook,
        BrandLinkedIn,
        BrandX,
        BrandVimeo,
        BrandTwitch,
        Grid,
        Search,
        Plus,
    ]
}

fn nondegenerate_count(items: &[super::SubPath]) -> usize {
    items.iter().filter(|s| span(&s.pts) > 0.05).count()
}

#[test]
fn shape_all_icons_resampled_and_finite() {
    for icon in all_icons() {
        let s = shape(icon);
        assert!(!s.paths.is_empty(), "{icon:?} has no extractable paths");
        for sp in &s.paths {
            assert_eq!(sp.pts.len(), super::SAMPLES);
            assert!(sp.width >= 0.0 && sp.fill >= 0.0 && sp.fill <= 1.0);
            for p in &sp.pts {
                assert!(
                    p.0.is_finite() && p.1.is_finite(),
                    "{icon:?} non-finite point"
                );
            }
        }
    }
}

#[test]
fn morph_chevron_pair_endpoints_match_exactly() {
    let left = shape(Icon::ChevronLeft);
    let right = shape(Icon::ChevronRight);
    assert_eq!(left.paths.len(), 1);
    assert_eq!(right.paths.len(), 1);
    let at0 = sample(Icon::ChevronLeft, Icon::ChevronRight, 0.0);
    let at1 = sample(Icon::ChevronLeft, Icon::ChevronRight, 1.0);
    for (a, b) in at0[0].pts.iter().zip(&left.paths[0].pts) {
        assert!((a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4);
    }
    for (a, b) in at1[0].pts.iter().zip(&right.paths[0].pts) {
        assert!((a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4);
    }
}

#[test]
fn morph_reversed_pair_is_geometrically_symmetric() {
    for (a, b) in [
        (Icon::Play, Icon::Pause),
        (Icon::ChevronLeft, Icon::ChevronRight),
        (Icon::Search, Icon::Close),
        (Icon::Folder, Icon::Settings),
    ] {
        for t in [0.2, 0.37, 0.5, 0.8] {
            let forward = sample(a, b, t);
            let backward = sample(b, a, 1.0 - t);
            assert_eq!(forward.len(), backward.len());
            for (x, y) in forward.iter().zip(&backward) {
                assert!((x.width - y.width).abs() < 1e-4);
                assert!((x.fill - y.fill).abs() < 1e-4);
                for (px, py) in x.pts.iter().zip(&y.pts) {
                    assert!((px.0 - py.0).abs() < 1e-4 && (px.1 - py.1).abs() < 1e-4);
                }
            }
        }
    }
}

#[test]
fn play_to_pause_grows_bar_and_fades_fill() {
    let at0 = sample(Icon::Play, Icon::Pause, 0.0);
    let at1 = sample(Icon::Play, Icon::Pause, 1.0);
    assert_eq!(
        nondegenerate_count(&at0),
        1,
        "t=0 only Play outline visible"
    );
    assert_eq!(nondegenerate_count(&at1), 2, "t=1 two Pause bars visible");
    assert!(at0.iter().all(|s| (s.fill - 1.0).abs() < 1e-4));
    assert!(at1.iter().all(|s| s.fill.abs() < 1e-4));
    assert!(
        at1.iter().any(|s| s.width > 3.0),
        "Pause stroke width preserved"
    );
    let play_shape = shape(Icon::Play);
    assert!(
        is_convex_play(&play_shape.paths[0].pts),
        "Play outline should be convex"
    );
}

fn is_convex_play(pts: &[(f32, f32)]) -> bool {
    super::is_convex(pts)
}

#[test]
fn morph_every_icon_with_representatives_stays_finite_and_bounded() {
    let reps = [
        Icon::Play,
        Icon::Pause,
        Icon::Close,
        Icon::ChevronDown,
        Icon::Search,
        Icon::Loader,
        Icon::BrandYouTube,
    ];
    for from in all_icons() {
        for to in reps {
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                for sp in sample(from, to, t) {
                    assert!((0.0..=1.0).contains(&sp.fill));
                    for p in &sp.pts {
                        assert!(p.0.is_finite() && p.1.is_finite());
                        assert!(p.0 > -30.0 && p.0 < 60.0 && p.1 > -30.0 && p.1 < 60.0);
                    }
                }
            }
        }
    }
}

#[test]
fn paint_state_headless_draws_transitions_and_snaps() {
    let ctx = Context::default();
    crate::core::theme::install(&ctx);
    for frame in 0..12 {
        let mut input = RawInput::default();
        input.time = Some(frame as f64 * 0.03);
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let center = pos2(100.0, 100.0);
                let current = if frame < 3 {
                    Icon::Play
                } else if frame < 7 {
                    Icon::Pause
                } else {
                    Icon::Play
                };
                current.paint_state(ui, Id::new("t.state"), center, Color32::WHITE, 20.0, false);
                current.paint_state(ui, Id::new("t.snap"), center, Color32::WHITE, 20.0, true);
                super::paint(
                    ui,
                    Icon::Play,
                    Icon::Pause,
                    0.5,
                    center,
                    Color32::WHITE,
                    20.0,
                );
                Icon::Reset.paint_motion(
                    ui,
                    Id::new("t.turn"),
                    center,
                    Color32::WHITE,
                    14.0,
                    frame % 2 == 0,
                    frame == 5,
                    0.0,
                    false,
                );
                Icon::Check.paint_reveal_once(
                    ui,
                    Id::new("t.reveal"),
                    center,
                    Color32::WHITE,
                    20.0,
                    false,
                );
            });
        });
    }
}

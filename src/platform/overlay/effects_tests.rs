use super::effects::{active_geometry_changed, active_unchanged, passive_needs_publish};
use super::{Effects, PublishedActive, PublishedPassive};
use crate::core::anim_report::{emit, Layer, Record, RecordVerdict};
use crate::platform::overlay::render;
use crate::Region;

fn region(w: i32) -> Region {
    Region {
        x: 1,
        y: 2,
        w,
        h: 40,
    }
}

fn published(selection: Option<Region>) -> PublishedActive {
    PublishedActive {
        selection,
        dragging: false,
        phase: 0,
        opacity: 255,
        hint_on: true,
        hint_text: "hint".into(),
        layout: render::ActiveLayout::default(),
    }
}

#[test]
fn active_unchanged_skips_identical_and_detects_every_visual_change() {
    let r = region(30);
    let r2 = region(31);
    let p = published(Some(r));
    let same = |p: &PublishedActive, sel, drag, phase, op, hint, text| {
        active_unchanged(Some(p), sel, drag, phase, op, hint, text)
    };
    assert!(same(&p, Some(r), false, 0, 255, true, "hint"));
    assert!(!same(&p, Some(r2), false, 0, 255, true, "hint"));
    assert!(!same(&p, Some(r), true, 0, 255, true, "hint"));
    assert!(!same(&p, Some(r), false, 1, 255, true, "hint"));
    assert!(!same(&p, Some(r), false, 0, 200, true, "hint"));
    assert!(!same(&p, Some(r), false, 0, 255, false, "hint"));
    assert!(!same(&p, Some(r), false, 0, 255, true, "other"));
    assert!(!active_unchanged(
        None,
        Some(r),
        false,
        0,
        255,
        true,
        "hint"
    ));
    let p2 = PublishedActive {
        hint_on: false,
        ..published(Some(r))
    };
    assert!(same(&p2, Some(r), false, 0, 255, false, "anything"));
}

#[test]
fn nav_geometry_change_invalidates_the_dim_layer_publish() {
    let nav = region(120);
    let panel = region(320);
    let mut p = published(None);
    p.layout.nav = nav;
    p.layout.panel = Some(panel);
    assert!(!active_geometry_changed(Some(&p), nav, Some(panel)));
    assert!(active_geometry_changed(
        Some(&p),
        Region {
            w: nav.w + 40,
            ..nav
        },
        Some(panel)
    ));
    assert!(active_geometry_changed(Some(&p), nav, None));
    assert!(!active_geometry_changed(None, nav, Some(panel)));
}

#[test]
fn passive_publish_skips_identical_effects_and_republishes_when_hidden() {
    let fx = Effects {
        opacity: 255,
        flash: Some((region(30), 10, 20)),
        ..Default::default()
    };
    let p = PublishedPassive {
        fx: fx.clone(),
        bounds: render::ActiveLayout::default().bounds,
    };
    assert!(!passive_needs_publish(Some(&p), true, &fx));
    assert!(passive_needs_publish(Some(&p), false, &fx));
    let changed = Effects {
        phase: 1,
        ..fx.clone()
    };
    assert!(passive_needs_publish(Some(&p), true, &changed));
    assert!(passive_needs_publish(None, true, &fx));
}

#[test]
fn anim_a_overlay_effects_transition_metrics() {
    let r = region(30);
    let r2 = region(40);
    let mut transitions = 0usize;
    let mut dedup = 0usize;
    let states = [
        (Some(r), false, 0usize, 255u8, true),
        (Some(r), true, 1, 255, true),
        (Some(r2), true, 2, 200, true),
        (None, false, 0, 0, false),
        (None, false, 0, 0, false),
    ];
    let mut prev = None;
    for (sel, drag, phase, op, hint) in states {
        if active_unchanged(prev.as_ref(), sel, drag, phase, op, hint, "hint") {
            dedup += 1;
        } else {
            transitions += 1;
            prev = Some(PublishedActive {
                selection: sel,
                dragging: drag,
                phase,
                opacity: op,
                hint_on: hint,
                hint_text: "hint".into(),
                layout: render::ActiveLayout::default(),
            });
        }
    }
    assert_eq!(transitions, 4);
    assert_eq!(dedup, 1);
    let mut fx = Effects {
        opacity: 255,
        fade: Some((Some(r), 255)),
        ..Default::default()
    };
    let mut published_passive: Option<PublishedPassive> = None;
    let mut publish_count = 0usize;
    for opacity in (0..=255).rev().step_by(15) {
        fx.fade = Some((Some(r), opacity as u8));
        if passive_needs_publish(published_passive.as_ref(), true, &fx) {
            publish_count += 1;
            published_passive = Some(PublishedPassive {
                fx: fx.clone(),
                bounds: render::ActiveLayout::default().bounds,
            });
        }
    }
    assert_eq!(publish_count, 18);
    let rec = Record::new(
        "overlay.effects.transition",
        Layer::A,
        "publish_dedup",
        RecordVerdict::Pass,
    )
    .value(dedup as f64)
    .threshold(0.0)
    .unit("publishes")
    .source("overlay_effects_adapter");
    let _ = emit(&rec);
    let rec = Record::new(
        "overlay.effects.transition",
        Layer::A,
        "transition_state",
        RecordVerdict::Pass,
    )
    .value(transitions as f64)
    .threshold(4.0)
    .unit("transitions")
    .source("overlay_effects_adapter");
    let _ = emit(&rec);
    let rec = Record::new(
        "overlay.effects.transition",
        Layer::A,
        "fade_publish_count",
        RecordVerdict::Pass,
    )
    .value(publish_count as f64)
    .threshold(0.0)
    .unit("publishes")
    .source("overlay_effects_adapter");
    let _ = emit(&rec);
}

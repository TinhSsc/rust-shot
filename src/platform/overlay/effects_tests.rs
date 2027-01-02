use super::effects::{
    active_dirty_bounds, active_geometry_changed, active_unchanged, passive_needs_publish,
};
use super::{BorderDraw, Effects, PublishedActive, PublishedPassive};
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
        handles: true,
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
    let same = |p: &PublishedActive, sel, drag, handles, op, hint, text| {
        active_unchanged(Some(p), sel, drag, handles, op, hint, text)
    };
    assert!(same(&p, Some(r), false, true, 255, true, "hint"));
    assert!(!same(&p, Some(r2), false, true, 255, true, "hint"));
    assert!(!same(&p, Some(r), true, true, 255, true, "hint"));
    assert!(!same(&p, Some(r), false, false, 255, true, "hint"));
    assert!(!same(&p, Some(r), false, true, 200, true, "hint"));
    assert!(!same(&p, Some(r), false, true, 255, false, "hint"));
    assert!(!same(&p, Some(r), false, true, 255, true, "other"));
    assert!(!active_unchanged(
        None,
        Some(r),
        false,
        true,
        255,
        true,
        "hint"
    ));
    let p2 = PublishedActive {
        hint_on: false,
        ..published(Some(r))
    };
    assert!(same(&p2, Some(r), false, true, 255, false, "anything"));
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
fn nav_geometry_change_repaints_only_old_and_new_bounds() {
    let full = Region {
        x: 0,
        y: 0,
        w: 800,
        h: 600,
    };
    let sel = Region {
        x: 500,
        y: 400,
        w: 100,
        h: 80,
    };
    let old = render::ActiveLayout {
        bounds: render::expand(sel, 2),
        nav: Region {
            x: 10,
            y: 10,
            w: 120,
            h: 40,
        },
        panel: Some(Region {
            x: 10,
            y: 56,
            w: 200,
            h: 100,
        }),
        ..Default::default()
    };
    let new = render::ActiveLayout {
        nav: Region {
            x: 10,
            y: 10,
            w: 180,
            h: 40,
        },
        panel: None,
        ..old
    };
    let dirty = active_dirty_bounds(&old, &new, full);
    assert_ne!(
        dirty, full,
        "geometry changes must stay a partial dirty rect"
    );
    for r in [old.nav, new.nav, old.panel.unwrap(), sel] {
        let grown = render::expand(r, 2);
        assert_eq!(
            grown.intersection(dirty),
            Some(grown),
            "dirty must cover {r:?}"
        );
    }
}

#[test]
fn passive_publish_skips_identical_effects_and_republishes_when_hidden() {
    let fx = Effects {
        opacity: 255,
        handles: true,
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
        handles: false,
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
        (Some(r), false, true, 255u8, true),
        (Some(r), true, true, 255, true),
        (Some(r2), true, true, 200, true),
        (None, false, true, 0, false),
        (None, false, true, 0, false),
    ];
    let mut prev = None;
    for (sel, drag, handles, op, hint) in states {
        if active_unchanged(prev.as_ref(), sel, drag, handles, op, hint, "hint") {
            dedup += 1;
        } else {
            transitions += 1;
            prev = Some(PublishedActive {
                selection: sel,
                dragging: drag,
                handles,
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

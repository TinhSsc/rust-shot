use super::*;

fn r(x: i32, y: i32, w: i32, h: i32) -> Region {
    Region { x, y, w, h }
}

#[test]
fn add_remove_reorder_and_labels() {
    let mut g = SourceGroup::new();
    let a = g.add(SourceKind::Region, r(0, 0, 100, 100), None);
    let b = g.add(SourceKind::Region, r(50, 50, 100, 100), None);
    assert_eq!(g.sources[0].label, "A");
    assert_eq!(g.sources[1].label, "B");
    assert_eq!(g.selected, Some(b));
    assert!(g.reorder(0, 1));
    assert_eq!(g.sources[0].id, b);
    assert_eq!(g.sources[1].label, "B");
    assert!(g.remove(a));
    assert_eq!(g.len(), 1);
    assert_eq!(g.selected, Some(b));
}

#[test]
fn undo_redo_roundtrip_and_zero_sources() {
    let mut g = SourceGroup::new();
    let a = g.add(SourceKind::Region, r(0, 0, 100, 100), None);
    g.update_selected(r(10, 10, 80, 80));
    assert_eq!(g.selected().unwrap().area, r(10, 10, 80, 80));
    assert!(g.undo());
    let after_undo_missing = g.selected();
    assert!(after_undo_missing.is_some());
    assert_eq!(g.sources.len(), 1);
    assert!(g.redo());
    assert_eq!(g.selected().unwrap().area, r(10, 10, 80, 80));
    assert!(g.remove(a));
    assert!(g.is_empty());
    assert!(!g.has_sources());
    assert!(g.undo());
    assert_eq!(g.len(), 1);
}

#[test]
fn move_resize_and_mask() {
    let screen = r(0, 0, 1000, 800);
    let mut g = SourceGroup::new();
    g.add(SourceKind::Region, r(100, 100, 200, 100), None);
    assert!(g.move_selected(-5, 0, screen));
    assert_eq!(g.selected().unwrap().area.x, 95);
    assert!(g.resize_selected(10, 10, screen));
    assert_eq!(
        (g.selected().unwrap().area.w, g.selected().unwrap().area.h),
        (210, 110)
    );
    assert_eq!(g.mask(), vec![g.selected().unwrap().area]);
    let first = g.selected().unwrap().id;
    g.add(SourceKind::Screen, r(0, 0, 1000, 800), None);
    assert_eq!(g.mask().len(), 2);
    assert_ne!(g.selected().unwrap().id, first);
}

#[test]
fn restore_marks_invalid_sources_and_keeps_valid() {
    let screen = r(0, 0, 1920, 1080);
    let areas = [r(0, 0, 100, 100), r(3000, 0, 100, 100)];
    let (g, invalid) = SourceGroup::restore_areas(&areas, screen);
    assert_eq!(g.len(), 1);
    assert_eq!(invalid, vec![1]);
    let mut g2 = SourceGroup::new();
    let inv = g2.restore(&areas, screen);
    assert_eq!(inv, vec![1]);
    assert_eq!(g2.len(), 1);
    assert_eq!(g2.sources[0].label, "A");
}

#[test]
fn output_count_for_source_mode() {
    use SourceMode::*;
    let mut g = SourceGroup::new();
    assert_eq!(g.expected_outputs(Auto), 1);
    assert_eq!(g.expected_outputs(Separate), 0);
    assert_eq!(g.expected_outputs(Merged), 0);
    assert_eq!(g.expected_outputs(Both), 1);
    g.add(SourceKind::Region, r(0, 0, 10, 10), None);
    assert_eq!(g.expected_outputs(Separate), 1);
    assert_eq!(g.expected_outputs(Merged), 1);
    assert_eq!(g.expected_outputs(Both), 1);
    g.add(SourceKind::Region, r(0, 0, 10, 10), None);
    assert_eq!(g.expected_outputs(Auto), 1);
    assert_eq!(g.expected_outputs(Separate), 2);
    assert_eq!(g.expected_outputs(Merged), 1);
    assert_eq!(g.expected_outputs(Both), 3);
}

#[test]
fn update_selected_source_keeps_or_clears_window_identity() {
    let mut g = SourceGroup::new();
    g.add(SourceKind::Window, r(0, 0, 100, 100), Some("42".into()));
    assert!(g.update_selected_source(r(5, 5, 100, 100), Some("42".into())));
    assert_eq!(g.selected().unwrap().identity.as_deref(), Some("42"));
    assert_eq!(g.selected().unwrap().kind, SourceKind::Window);
    assert!(!g.update_selected_source(r(5, 5, 100, 100), Some("42".into())));
    assert!(g.update_selected_source(r(5, 5, 100, 100), None));
    assert_eq!(g.selected().unwrap().identity, None);
    assert_eq!(g.selected().unwrap().kind, SourceKind::Region);
}

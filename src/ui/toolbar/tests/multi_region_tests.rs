use super::*;
use crate::core::source::SourceKind;

#[test]
fn multi_region_row_shows_only_for_video_and_seeds_source_a() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((10, 20), (410, 220)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Photo;
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(!texts(&out).iter().any(|t| t == "Chọn nhiều vùng"));
    s.mode = Mode::Video;
    s.selection = Some(area);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Chọn nhiều vùng"));
    let row = text_rect(&out, "Chọn nhiều vùng").center();
    click_at(&ctx, &mut s, row);
    assert!(s.prefs.video.multi_source);
    assert_eq!(s.sources.len(), 1);
    assert_eq!(s.sources.selected().map(|s| s.area), Some(area));
    assert_eq!(s.sources.sources[0].label, "A");
}

#[test]
fn add_video_source_replaces_in_single_mode_and_appends_in_multi_mode() {
    let a = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let c = Region::between((0, 300), (300, 500)).unwrap();
    let mut s = State::default();
    s.mode = Mode::Video;
    s.add_video_source(SourceKind::Region, a, None);
    assert_eq!(s.sources.len(), 1);
    s.add_video_source(SourceKind::Region, b, None);
    assert_eq!(s.sources.len(), 1);
    assert_eq!(s.sources.selected().map(|x| x.area), Some(b));
    s.selection = Some(b);
    s.set_multi_region(true);
    assert_eq!(s.sources.len(), 1);
    s.add_video_source(SourceKind::Region, c, None);
    assert_eq!(s.sources.len(), 2);
    let labels: Vec<_> = s.sources.sources.iter().map(|x| x.label.clone()).collect();
    assert_eq!(labels, vec!["A".to_owned(), "B".to_owned()]);
    assert_eq!(s.sources.selected().map(|x| x.area), Some(c));
    s.set_multi_region(false);
    assert_eq!(s.sources.len(), 0);
    assert_eq!(s.selection, Some(c));
}

#[test]
fn source_list_renders_each_area_and_survives_delete() {
    let ctx = Context::default();
    setup(&ctx);
    let a = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    s.prefs.video.multi_source = true;
    s.selection = Some(a);
    s.sources.add(SourceKind::Region, a, None);
    s.sources.add(SourceKind::Region, b, None);
    s.selection = Some(b);
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(all.contains("Nguồn"), "{all}");
    assert!(all.contains("A   320×180"), "{all}");
    assert!(all.contains("B   400×200"), "{all}");
    let id = s.sources.selected.unwrap();
    assert!(s.sources.remove(id));
    assert_eq!(s.sources.len(), 1);
    assert_eq!(
        s.sources.selected().map(|x| x.label.clone()),
        Some("A".into())
    );
}

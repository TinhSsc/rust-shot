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
fn scope_pill_labels_stay_on_one_line_inside_the_panel() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    s.selection = Some(Region::between((0, 0), (320, 180)).unwrap());
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    for label in [
        "Chọn vùng",
        "Cửa sổ",
        "Toàn màn hình",
        "Vùng gần nhất",
        "Chọn nhiều vùng",
    ] {
        let g = out
            .shapes
            .iter()
            .find_map(|sh| match &sh.shape {
                Shape::Text(t)
                    if t.galley.text() == label && t.visual_bounding_rect().min.y >= 60. =>
                {
                    Some(t.galley.clone())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing pill label {label}"));
        assert_eq!(g.rows.len(), 1, "{label} wrapped onto several lines");
        assert!(!g.elided, "{label} was cut");
        assert!(
            g.size().x <= s.panel_width(),
            "{label} is wider than the panel"
        );
    }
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

fn drafts(profiles: &[(&str, &str)]) -> crate::core::export::ExportSet {
    use crate::core::export::{catalog, ExportSet, OutputDraft, RunMode};
    let outputs = profiles
        .iter()
        .enumerate()
        .map(|(i, (preset, suffix))| {
            let mut d = catalog::draft_from_preset(preset, &format!("o{i}"), suffix, true)
                .unwrap_or_else(|| OutputDraft {
                    id: format!("o{i}"),
                    name: format!("O{i}"),
                    ..Default::default()
                });
            d.follow_source = true;
            d.fps = 30;
            d.fps_source = false;
            d.encode.video_kbps = 600;
            d
        })
        .collect();
    ExportSet {
        template: "preflight".into(),
        mode: RunMode::Simultaneous,
        outputs,
    }
}

#[test]
fn preflight_counts_files_from_resolved_plan_for_profiles_and_sources() {
    let area = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let mut s = State::default();
    s.mode = Mode::Video;
    s.selection = Some(area);
    s.prefs.export.draft = drafts(&[("youtube.low", "one")]);
    let one = s.preflight().expect("preflight");
    assert_eq!(one.files, 1);
    assert_eq!(one.outputs.len(), 1);
    assert_eq!(one.sources.len(), 1);
    assert_eq!(one.sources[0].label, "A");
    assert_eq!(one.sources[0].area, area);
    assert!(one.outputs[0].width > 0 && one.outputs[0].fps > 0);
    s.prefs.export.draft = drafts(&[("youtube.low", "one"), ("youtube.low", "two")]);
    let two = s.preflight().unwrap();
    assert_eq!(two.files, 2);
    assert_eq!(two.outputs.len(), 2);
    s.prefs.video.multi_source = true;
    s.prefs.export.draft = drafts(&[("youtube.low", "one")]);
    s.sources.add(SourceKind::Region, area, None);
    s.sources.add(SourceKind::Region, b, None);
    s.selection = Some(b);
    for mode in [
        crate::core::source::SourceMode::Merged,
        crate::core::source::SourceMode::Separate,
        crate::core::source::SourceMode::Both,
    ] {
        s.prefs.sources = mode;
        let pf = s.preflight().expect("multi preflight");
        assert_eq!(pf.sources.len(), 2, "{mode:?}");
        assert_eq!(pf.files, pf.outputs.len(), "{mode:?}");
        let p = &s.prefs;
        let input = crate::core::export::resolve::PlanInput {
            source: b,
            sources: s.sources.areas(),
            source_fps: p.video.fps.max(1),
            dir: p.directories[1].clone(),
            prefix: p.prefix.clone(),
            session: "preflight".into(),
            probe: p.export.probe.clone(),
            source_mode: p.sources,
            merge_layout: p.merge_layout,
            vi: p.lang == Language::Vi,
            intermediate: p.video.intermediate,
        };
        let plan = crate::core::export::resolve::resolve(&p.export.draft, &input).unwrap();
        assert_eq!(pf.files, plan.outputs.len(), "{mode:?}");
    }
}

#[test]
fn recent_area_description_and_label_show_size_and_kind() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((10, 10), (310, 210)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.prefs.area = Some(area);
    s.scope_kind = ScopeKind::Recent;
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        texts(&out).iter().any(|t| t == "Vùng gần nhất"),
        "recent row keeps its label"
    );
    let hints = crate::platform::tooltips::take_hints(&ctx);
    assert!(
        hints.iter().any(|(_, l)| l.contains("Vùng · 300×200")),
        "{hints:?}"
    );
    let screen = crate::ui::toolbar::panels::platform_screen();
    s.prefs.area = Some(screen);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let hints = crate::platform::tooltips::take_hints(&ctx);
    assert!(
        hints
            .iter()
            .any(|(_, l)| l.contains(&format!("Toàn màn hình · {}×{}", screen.w, screen.h))),
        "{hints:?}"
    );
    s.prefs.remember_area = false;
    s.prefs.area = None;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        !texts(&out).iter().any(|t| t.contains("Toàn màn hình · ")),
        "descriptions are tooltips, not painted rows"
    );
    let hints = crate::platform::tooltips::take_hints(&ctx);
    assert!(
        hints
            .iter()
            .any(|(_, l)| l.contains("Sử dụng lại vùng trước đó.")),
        "{hints:?}"
    );
}

#[test]
fn replace_source_updates_only_target_and_keeps_selection() {
    let a = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let c = Region::between((10, 300), (310, 500)).unwrap();
    let mut s = State::default();
    s.mode = Mode::Video;
    s.prefs.video.multi_source = true;
    let id_a = s.sources.add(SourceKind::Region, a, None);
    let id_b = s.sources.add(SourceKind::Region, b, None);
    s.selection = Some(c);
    assert!(crate::ui::toolbar::panels::replace_source(&mut s, id_b, c));
    assert_eq!(s.sources.sources.len(), 2);
    assert_eq!(s.sources.sources[0].id, id_a);
    assert_eq!(s.sources.sources[0].area, a);
    assert_eq!(s.sources.sources[1].id, id_b);
    assert_eq!(s.sources.sources[1].area, c);
    assert_eq!(s.sources.selected, Some(id_b));
    assert_eq!(s.selection, Some(c));
    s.selection = None;
    assert!(!crate::ui::toolbar::panels::replace_source(&mut s, id_a, c));
    assert_eq!(s.sources.sources[0].area, a);
}

#[test]
fn source_list_shows_kind_and_keeps_old_sources_warning() {
    let ctx = Context::default();
    setup(&ctx);
    let a = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    s.prefs.video.multi_source = true;
    s.sources.add(SourceKind::Region, a, None);
    s.sources.add(SourceKind::Region, b, None);
    s.selection = Some(b);
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(all.contains("A   320×180"), "{all}");
    assert!(all.contains("Vùng"), "{all}");
    assert!(
        all.contains("Nguồn cũ vẫn được giữ; video sẽ ghép 2"),
        "{all}"
    );
}

#[test]
fn preflight_panel_lists_sources_outputs_and_file_count() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((0, 0), (320, 180)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    s.selection = Some(area);
    s.prefs.export.draft = drafts(&[("youtube.low", "one"), ("youtube.low", "two")]);
    s.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(all.contains("Trước khi quay"), "{all}");
    assert!(all.contains("Đầu ra"), "{all}");
    assert!(all.contains("Sẽ tạo 2 tệp"), "{all}");
    assert!(all.contains("30 FPS"), "{all}");
}

#[test]
fn hints_only_show_for_enabled_multi_sources_and_profiles() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((0, 0), (320, 180)).unwrap();
    let b = Region::between((400, 0), (800, 200)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.mode = Mode::Video;
    s.selection = Some(area);
    s.panel = Panel::Scope;
    s.prefs.export.draft = drafts(&[("youtube.low", "one")]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(
        !all.contains("Nhiều vùng được thêm vào video ghép"),
        "{all}"
    );
    assert!(!all.contains("Nhiều profile đang bật"), "{all}");
    s.prefs.export.draft = drafts(&[("youtube.low", "one"), ("youtube.low", "two")]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(
        all.contains("Nhiều profile đang bật: sẽ tạo 2 tệp"),
        "{all}"
    );
    assert!(
        !all.contains("Nhiều vùng được thêm vào video ghép"),
        "{all}"
    );
    s.prefs.export.draft = drafts(&[("youtube.low", "one")]);
    s.prefs.video.multi_source = true;
    s.sources.add(SourceKind::Region, area, None);
    s.sources.add(SourceKind::Region, b, None);
    s.selection = Some(b);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(all.contains("Nhiều vùng được thêm vào video ghép"), "{all}");
    assert!(!all.contains("Nhiều profile đang bật"), "{all}");
    s.prefs.lang = Language::En;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out).join("\n");
    assert!(
        all.contains("Multiple areas are added to the merged video"),
        "{all}"
    );
}

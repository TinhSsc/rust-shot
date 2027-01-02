use crate::ui::toolbar::tests::{click_at, frame, notice, text_rect, texts};
use crate::ui::toolbar::{setup, Command, Notice, NoticeRow, Panel, State, EXPORT_GROUP, WIDTH};
use eframe::egui::*;
use std::path::PathBuf;
use std::time::Instant;

#[test]
fn result_card_sits_below_the_nav_without_expanding_it() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.notices.push(notice(
        "Đã chụp ảnh",
        "1280 × 720 · PNG\nĐã lưu và sao chép vào clipboard.",
        false,
    ));
    s.notices.last_mut().unwrap().path = Some(PathBuf::from("shot.png"));
    let (out, cmd) = frame(&ctx, &mut s, vec![]);
    assert!(cmd.is_none());
    assert_eq!(s.panel_width(), WIDTH);
    assert_eq!(s.dimensions(&ctx, 850.), (442., 74.));
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Đã chụp ảnh"));
    assert!(all.iter().any(|t| t.contains("1280 × 720 · PNG")));
    assert!(all.iter().any(|t| t.contains("clipboard")));
    assert!(!all.iter().any(|t| t == "Hoàn tất"));

    let cmd = click_at(&ctx, &mut s, pos2(397., 97.));
    assert!(matches!(cmd, Some(Command::Open(_))));
    click_at(&ctx, &mut s, pos2(478., 97.));
    assert!(s.notices.is_empty());
}

#[test]
fn multi_result_card_lists_every_file_and_grows() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.notices.push(Notice {
        rows: vec![
            NoticeRow {
                label: "A · one.mp4".into(),
                path: Some(std::path::PathBuf::from("one.mp4")),
                error: None,
                retry: None,
                profile: None,
                meta: None,
            },
            NoticeRow {
                label: "B · two.mp4".into(),
                path: None,
                error: Some("disk full".into()),
                retry: None,
                profile: None,
                meta: None,
            },
        ],
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
        copy_failed: false,
        title: "Đã lưu 1/2".into(),
        message: "00:12".into(),
        error: true,
        path: None,
        image: None,
        id: 1,
        kind: crate::ui::toolbar::NoticeKind::Warning,
        created: Instant::now(),
        remaining: std::time::Duration::from_secs(5),
        total: std::time::Duration::from_secs(5),
        shown: std::time::Duration::ZERO,
        count: 1,
        collapsed: false,
        retry: None,
    });
    let (_, h) = s.dimensions(&ctx, 850.);
    assert_eq!(h, 200.);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let labels = texts(&out);
    for row in [
        "A · one.mp4",
        "B · two.mp4",
        s.prefs.lang.text().flow_saved,
        s.prefs.lang.text().flow_error,
    ] {
        assert!(labels.iter().any(|l| l == row), "{labels:?}");
    }
}

#[test]
fn session_retry_multiple_failures_offers_one_action() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    let mut n = notice("0/2", "", true);
    for label in ["MP4", "WebM"] {
        n.rows.push(NoticeRow {
            label: label.into(),
            path: None,
            error: Some("disk full".into()),
            retry: Some("session-a".into()),
            profile: None,
            meta: None,
        });
    }
    s.notices.push(n);
    let out = frame(&ctx, &mut s, vec![]).0;
    let retry = s.prefs.lang.text().retry;
    assert_eq!(texts(&out).iter().filter(|l| *l == retry).count(), 1);
    let pos = text_rect(&out, retry).center();
    assert!(matches!(
        click_at(&ctx, &mut s, pos),
        Some(Command::RetryDeferred(id)) if id == "session-a"
    ));
}

#[test]
fn export_panel_expands_nav_to_its_own_width_and_renders() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = crate::ui::toolbar::EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    s.export.issues = crate::features::export::validate::validate(&s.prefs.export.draft);
    assert_eq!(s.panel_width(), 580.);
    let (w, h) = s.dimensions(&ctx, 850.);
    assert_eq!(h, 420.);
    assert_eq!(w, 442.);
    let (out, cmd) = frame(&ctx, &mut s, vec![]);
    assert!(cmd.is_none());
    assert!(out.shapes.len() > 20);
}

#[test]
fn export_cancel_restores_the_applied_set() {
    let mut s = State::default();
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    assert!(s.prefs.export.apply().is_empty());
    s.prefs.export.draft.outputs[0].width = 1280;
    s.prefs.export.discard();
    assert_eq!(s.prefs.export.draft.outputs[0].width, 1920);
}

#[test]
fn settings_video_add_menu_keeps_capture_idle() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Settings,
        ..Default::default()
    };
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let pos = text_rect(&out, "Quay video").center();
    let _ = click_at(&ctx, &mut s, pos);
    assert_eq!(s.group, 2);
    let pos = crate::ui::toolbar::tests::scroll_until(&ctx, &mut s, "+ Thêm").center();
    assert!(click_at(&ctx, &mut s, pos).is_none());
    let labels = texts(&frame(&ctx, &mut s, vec![]).0);
    assert!(labels.iter().any(|l| l == "Đổi mẫu"), "{labels:?}");
    assert_eq!(s.group, 2);
    assert!(!s.selecting && s.status.is_none());
}

#[test]
fn export_editor_controls_stay_visible_and_edits_survive_switches() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    crate::features::export::adapter::open_editor(&mut s, 1);
    let locate = |s: &mut State, labels: &[&str]| {
        let (out, _) = frame(&ctx, s, vec![]);
        out.shapes
            .iter()
            .find_map(|item| {
                if let epaint::Shape::Text(t) = &item.shape {
                    if labels.contains(&t.galley.text()) {
                        let r = t.galley.rect.translate(t.pos.to_vec2());
                        assert!(
                            item.clip_rect.expand(1.).contains_rect(r),
                            "{labels:?} {r:?} {:?}",
                            item.clip_rect
                        );
                        return Some(r.center());
                    }
                }
                None
            })
            .unwrap_or_else(|| panic!("missing {labels:?}"))
    };
    frame(&ctx, &mut s, vec![]);
    for labels in [
        ["Xong", "Done"],
        ["Đặt lại", "Reset"],
        ["Hủy", "Cancel"],
        ["Chi tiết", "Detail"],
    ] {
        locate(&mut s, &labels);
    }
    let d = &mut s.export.editor.as_mut().unwrap().draft;
    let mut c = d.comp();
    c.layout = crate::features::export::FrameLayout::Free;
    c.zoom = 1.73;
    d.set_comp(c);
    for name in ["YouTube", "TikTok"] {
        let pos = locate(&mut s, &[name]);
        click_at(&ctx, &mut s, pos);
    }
    assert_eq!(s.export.editor.as_ref().unwrap().draft.comp().zoom, 1.73);
    let done = locate(&mut s, &["Xong", "Done"]);
    click_at(&ctx, &mut s, done);
    assert_eq!(s.prefs.export.draft.outputs[1].comp().zoom, 1.73);
    crate::features::export::adapter::open_editor(&mut s, 1);
    let cancel = locate(&mut s, &["Hủy", "Cancel"]);
    click_at(&ctx, &mut s, cancel);
    assert!(s.export.editor.is_none());
    assert_eq!(s.prefs.export.draft.outputs[1].comp().zoom, 1.73);
}

#[test]
fn i18n_export_editor_ratio_labels_follow_language() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = crate::i18n::Language::En;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    s.prefs.export.draft.outputs[0].follow_source = true;
    s.prefs.export.draft.outputs[0].ratio = "source".into();
    crate::features::export::adapter::open_editor(&mut s, 0);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Source"), "{all:?}");
    assert!(!all.iter().any(|t| t.contains("Theo nguồn")), "{all:?}");
}

#[test]
fn i18n_export_pick_custom_platform_follows_language() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = crate::i18n::Language::En;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    s.export.view = crate::ui::toolbar::ExportView::Pick;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Custom"), "{all:?}");
    assert!(!all.iter().any(|t| t.contains("Tuỳ chỉnh")), "{all:?}");
}

#[test]
fn i18n_export_builtin_template_labels_follow_language() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = crate::i18n::Language::En;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    s.export.view = crate::ui::toolbar::ExportView::Library;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t.contains("One recording")), "{all:?}");
    assert!(!all.iter().any(|t| t.contains("Một lần quay")), "{all:?}");
}

#[test]
fn i18n_export_applied_template_output_names_follow_language() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::En;
    let source_fps = s.source_fps();
    let bar_source = s.bar_source();
    let mut a = crate::features::export::ui::Ctx {
        prefs: &mut s.prefs,
        export: &mut s.export,
        source_fps,
        bar_source,
    };
    crate::features::export::ui::apply_template(&mut a, "Một lần quay · Ba tỷ lệ");
    assert_eq!(s.prefs.export.draft.outputs[2].name, "Square");
}

fn export_page_state() -> State {
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.export.issues = crate::features::export::validate::validate(&s.prefs.export.draft);
    s
}

#[test]
fn output_cards_show_summary_quality_chips_and_add_button() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = export_page_state();
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    s.prefs.export.draft.outputs[0].follow_source = false;
    s.export.issues = crate::features::export::validate::validate(&s.prefs.export.draft);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    for want in [
        "Đầu ra",
        "+ Thêm đầu ra",
        "Cao",
        "Tiêu chuẩn",
        "Tiết kiệm",
        "Tối đa 3 đầu ra",
        "1 tệp · MP4 · 1920×1080 · 30 FPS",
    ] {
        assert!(all.iter().any(|t| t == want), "missing {want:?}: {all:?}");
    }
}

#[test]
fn add_menu_lists_presets_and_adds_output() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = export_page_state();
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let add = text_rect(&out, "+ Thêm đầu ra").center();
    click_at(&ctx, &mut s, add);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    for want in ["Cấu hình sẵn", "YouTube 16:9", "Tùy chỉnh…"] {
        assert!(all.iter().any(|t| t == want), "missing {want:?}: {all:?}");
    }
    let pick = text_rect(&out, "YouTube 16:9").center();
    click_at(&ctx, &mut s, pick);
    assert_eq!(s.prefs.export.draft.outputs.len(), 2);
    assert_eq!(s.prefs.export.draft.outputs[1].name, "YouTube 16:9");
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(!texts(&out).iter().any(|t| t == "Cấu hình sẵn"));
}

#[test]
fn detail_page_renders_fields_and_save_cancel() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = export_page_state();
    {
        let source_fps = s.source_fps();
        let bar_source = s.bar_source();
        let mut a = crate::features::export::ui::Ctx {
            prefs: &mut s.prefs,
            export: &mut s.export,
            source_fps,
            bar_source,
        };
        crate::features::export::ui::open_detail(&mut a, 0, false);
    }
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t.contains("Chỉnh đầu ra ·")), "{all:?}");
    for want in [
        "Tên hiển thị",
        "Nền tảng",
        "Định dạng · codec",
        "Tỷ lệ khung",
        "Kích thước · FPS",
        "Lưu thay đổi",
        "Hủy",
    ] {
        assert!(all.iter().any(|t| t == want), "missing {want:?}: {all:?}");
    }
    let cancel = text_rect(&out, "Hủy").center();
    click_at(&ctx, &mut s, cancel);
    assert_eq!(s.export.view, crate::ui::toolbar::ExportView::Basic);
}

#[test]
fn custom_menu_adds_then_cancel_restores_draft() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = export_page_state();
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let add = text_rect(&out, "+ Thêm đầu ra").center();
    click_at(&ctx, &mut s, add);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let custom = text_rect(&out, "Tùy chỉnh…").center();
    click_at(&ctx, &mut s, custom);
    assert_eq!(s.export.view, crate::ui::toolbar::ExportView::Detail);
    assert_eq!(s.prefs.export.draft.outputs.len(), 2);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let cancel = text_rect(&out, "Hủy").center();
    click_at(&ctx, &mut s, cancel);
    assert_eq!(s.export.view, crate::ui::toolbar::ExportView::Basic);
    assert_eq!(s.prefs.export.draft.outputs.len(), 1);
}

#[test]
fn i18n_export_output_menu_labels_follow_language() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = export_page_state();
    s.prefs.lang = crate::i18n::Language::En;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "+ Add output"), "{all:?}");
    assert!(all.iter().any(|t| t == "Outputs"), "{all:?}");
    let add = text_rect(&out, "+ Add output").center();
    click_at(&ctx, &mut s, add);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Presets"), "{all:?}");
    assert!(all.iter().any(|t| t == "Custom…"), "{all:?}");
    let custom = text_rect(&out, "Custom…").center();
    click_at(&ctx, &mut s, custom);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(
        all.iter().any(|t| t.contains("Outputs · Custom")),
        "{all:?}"
    );
    assert!(all.iter().any(|t| t == "+ Add output"), "{all:?}");
}

#[test]
fn export_detail_ratio_chips_wrap_inside_panel() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = crate::i18n::Language::Vi;
    s.export_page = Some(crate::features::export::adapter::page);
    s.panel = Panel::Settings;
    s.group = EXPORT_GROUP;
    s.prefs.export.draft = crate::features::export::catalog::builtin_template(0).unwrap();
    crate::features::export::adapter::open_output_detail(&mut s, 0, false);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    for label in [
        "Theo nguồn",
        "16:9",
        "9:16",
        "1:1",
        "4:3",
        "4:5",
        "21:9",
        "Tuỳ chỉnh",
    ] {
        let (r, clip) = out
            .shapes
            .iter()
            .find_map(|item| {
                if let epaint::Shape::Text(t) = &item.shape {
                    if t.galley.text() == label {
                        return Some((t.galley.rect.translate(t.pos.to_vec2()), item.clip_rect));
                    }
                }
                None
            })
            .unwrap_or_else(|| panic!("missing ratio chip {label}"));
        assert!(
            clip.expand(1.).contains_rect(r),
            "ratio chip {label} clipped: {r:?} outside {clip:?}"
        );
    }
}

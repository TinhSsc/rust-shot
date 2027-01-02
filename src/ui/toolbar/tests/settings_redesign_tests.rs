use super::*;

fn collect_scrolled_texts(ctx: &Context, s: &mut State, steps: usize) -> Vec<String> {
    let mut all = Vec::new();
    frame(ctx, s, vec![Event::PointerMoved(pos2(320., 280.))]);
    for _ in 0..steps {
        let (out, _) = frame(
            ctx,
            s,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., -260.),
                modifiers: Modifiers::NONE,
            }],
        );
        all.extend(texts(&out));
    }
    all
}

fn scroll_to_top(ctx: &Context, s: &mut State) {
    for _ in 0..15 {
        frame(
            ctx,
            s,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., 420.),
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

fn settings_state(lang: Language, group: usize) -> (Context, State) {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Settings,
        group,
        ..Default::default()
    };
    s.prefs.lang = lang;
    s.prefs.reduce_motion = true;
    (ctx, s)
}

#[test]
fn settings_sidebar_has_seven_ordered_pages_with_notifications_before_about() {
    let (ctx, mut s) = settings_state(Language::Vi, 0);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let names = [
        "Chung",
        "Chụp ảnh",
        "Quay video",
        "Nơi lưu",
        "Phím tắt",
        "Thông báo",
        "Giới thiệu",
    ];
    for pair in names.windows(2) {
        assert!(text_rect(&out, pair[0]).min.y < text_rect(&out, pair[1]).min.y);
    }
    assert_eq!(options::PAGE_COUNT, 7);
    assert_eq!(SHORTCUTS_GROUP, 4);

    let (en_out, _) = {
        s.prefs.lang = Language::En;
        frame(&ctx, &mut s, vec![])
    };
    let en_all = texts(&en_out);
    assert!(en_all.iter().any(|t| t == "Notifications"));
}

#[test]
fn settings_sidebar_collapse_renders_icons_and_keeps_switching() {
    let (ctx, mut s) = settings_state(Language::Vi, 0);
    s.prefs.sidebar_collapsed = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(!all.iter().any(|t| t == "Quay video"));
    assert!(out.shapes.len() > 10);
    s.prefs.sidebar_collapsed = false;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    click_at(&ctx, &mut s, text_rect(&out, "Thông báo").center());
    frame(&ctx, &mut s, vec![]);
    assert_eq!(s.group, options::PAGE_NOTIFICATIONS);
    assert_eq!(s.prefs.settings_page, options::PAGE_NOTIFICATIONS);
}

#[test]
fn notifications_page_holds_display_and_sounds_separate_from_general_effects() {
    let (ctx, mut s) = settings_state(Language::Vi, options::PAGE_NOTIFICATIONS);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(collect_scrolled_texts(&ctx, &mut s, 4));
    for label in [
        "Hiển thị",
        "Báo hoàn tất",
        "Âm báo",
        "Bật âm báo ứng dụng",
        "Tiếng màn trập",
    ] {
        assert!(all.iter().any(|t| t == label), "missing {label}");
    }

    let (ctx, mut g) = settings_state(Language::Vi, 0);
    g.settings_jump = Some(SettingsJump {
        section: SettingsSection::Effects,
        anchor: "general.effects",
    });
    let (out, _) = frame(&ctx, &mut g, vec![]);
    let mut gall = texts(&out);
    gall.extend(collect_scrolled_texts(&ctx, &mut g, 4));
    assert!(gall.iter().any(|t| t == "Mờ nền khi chọn vùng"));
    assert!(!gall.iter().any(|t| t == "Tiếng màn trập"));
}

#[test]
fn legacy_saved_settings_page_remaps_about_and_idle_restores_page() {
    use crate::settings::preferences::remap_legacy_settings_page;
    assert_eq!(remap_legacy_settings_page(5), 6);
    assert_eq!(remap_legacy_settings_page(6), 6);
    assert_eq!(remap_legacy_settings_page(2), 2);
    assert_eq!(remap_legacy_settings_page(42), 0);

    let mut prefs = Preferences::default();
    prefs.settings_page = 6;
    let s = State::idle(prefs);
    assert_eq!(s.group, 6);
}

#[test]
fn video_page_groups_controls_and_keeps_advanced_collapsed_by_default() {
    let (ctx, mut s) = settings_state(Language::Vi, 2);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(collect_scrolled_texts(&ctx, &mut s, 14));
    for label in [
        "Đếm ngược",
        "Quay con trỏ",
        "Ghi trung gian",
        "Đổi mẫu",
        "Giữ nguồn sau khi xuất",
    ] {
        assert!(!all.iter().any(|x| x == label), "unexpected {label}");
    }
    for label in [
        "Tốc độ khung hình",
        "Chất lượng",
        "Thiết bị và âm lượng",
        "Đầu ra",
        "+ Thêm",
        "Nâng cao",
    ] {
        assert!(all.iter().any(|x| x == label), "missing {label}: {all:?}");
    }
    scroll_to_top(&ctx, &mut s);
    let labels = texts(&frame(&ctx, &mut s, vec![]).0);
    for label in ["Tốc độ khung hình", "Chất lượng"] {
        assert_eq!(labels.iter().filter(|l| l.as_str() == label).count(), 1);
    }

    s.settings_jump = Some(SettingsJump {
        section: SettingsSection::VideoAdvanced,
        anchor: "video.advanced",
    });
    frame(&ctx, &mut s, vec![]);
    let after = collect_scrolled_texts(&ctx, &mut s, 4);
    assert!(after.iter().any(|t| t == "Ghi trung gian"));
    assert!(after.iter().any(|t| t == "Giữ nguồn sau khi xuất"));
}

#[test]
fn video_output_cards_support_edit_and_delete_without_leaving_page() {
    let (ctx, mut s) = settings_state(Language::Vi, 2);
    let second = crate::core::export::OutputDraft {
        id: "out2".into(),
        name: "TikTok".into(),
        ..Default::default()
    };
    s.prefs.export.draft.outputs.push(second);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let row = text_rect(&out, "TikTok").center();
    assert!(click_at(&ctx, &mut s, row).is_none());
    let labels = texts(&frame(&ctx, &mut s, vec![]).0);
    assert!(labels.iter().any(|l| l == "+ Thêm tùy chỉnh"), "{labels:?}");
    assert_eq!(s.group, 2);
    frame(&ctx, &mut s, vec![]);
    let more = crate::platform::tooltips::hints(&ctx)
        .into_iter()
        .filter(|(_, label)| label == crate::i18n::text(true).more)
        .min_by(|(a, _), (b, _)| a.center().y.total_cmp(&b.center().y))
        .map(|(r, _)| r.center())
        .expect("more icon button tooltip");
    click_at(&ctx, &mut s, more);
    let out = frame(&ctx, &mut s, vec![]).0;
    let delete = text_rect(&out, "Xóa").center();
    click_at(&ctx, &mut s, delete);
    assert_eq!(s.prefs.export.draft.outputs.len(), 1);
    assert_eq!(s.prefs.export.draft.outputs[0].id, "out2");
}

#[test]
fn storage_page_shows_three_blocks_and_live_filename_preview() {
    let (ctx, mut s) = settings_state(Language::Vi, 3);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(collect_scrolled_texts(&ctx, &mut s, 6));
    for label in ["Thư mục ảnh", "Thư mục video", "Tên tệp"] {
        assert!(all.iter().any(|t| t == label), "missing {label}");
    }
    assert!(all.iter().any(|t| t.starts_with("Ví dụ:")));
}

fn visible_text_rect(out: &FullOutput, want: &str) -> Option<Rect> {
    out.shapes.iter().find_map(|item| {
        if let epaint::Shape::Text(t) = &item.shape {
            if t.galley.text() == want {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                return item.clip_rect.expand(1.).contains_rect(r).then_some(r);
            }
        }
        None
    })
}

#[test]
fn settings_cards_do_not_stretch_to_fill_panel_height() {
    let (ctx, mut s) = settings_state(Language::Vi, 3);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let first = visible_text_rect(&out, "Thư mục ảnh").expect("first storage card visible");
    let second = visible_text_rect(&out, "Thư mục video")
        .expect("second storage card visible without scroll");
    let third =
        visible_text_rect(&out, "Tên tệp").expect("third storage card visible without scroll");
    assert!(second.min.y - first.min.y < 140., "{first:?} {second:?}");
    assert!(third.min.y - second.min.y < 140., "{second:?} {third:?}");

    let (ctx, mut a) = settings_state(Language::Vi, options::PAGE_ABOUT);
    let (out, _) = frame(&ctx, &mut a, vec![]);
    let update = visible_text_rect(&out, "Cập nhật phần mềm").expect("update card visible");
    let ffmpeg = visible_text_rect(&out, "FFmpeg").expect("ffmpeg card visible without scroll");
    assert!(ffmpeg.min.y - update.min.y < 140., "{update:?} {ffmpeg:?}");
}

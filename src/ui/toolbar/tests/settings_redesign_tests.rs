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

fn frame_with_visible(ctx: &Context, s: &mut State, want: &str) -> Vec<String> {
    scroll_to_top(ctx, s);
    for _ in 0..12 {
        let (out, _) = frame(
            ctx,
            s,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., -240.),
                modifiers: Modifiers::NONE,
            }],
        );
        if let Some(r) = find_text(&out, want) {
            if r.center().y > 100. && r.center().y < 430. {
                return texts(&out);
            }
        }
    }
    panic!("text {want:?} not visible after scrolling");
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
    assert!(all.iter().any(|t| t == "Đếm ngược"));
    assert!(all.iter().any(|t| t == "Quay con trỏ"));
    assert!(all.iter().any(|t| t == "Cấu hình xuất…"));
    let countdown_frame = frame_with_visible(&ctx, &mut s, "Đếm ngược");
    assert_eq!(
        countdown_frame
            .iter()
            .filter(|t| t.as_str() == "Đếm ngược")
            .count(),
        1
    );
    let cursor_frame = frame_with_visible(&ctx, &mut s, "Quay con trỏ");
    assert_eq!(
        cursor_frame
            .iter()
            .filter(|t| t.as_str() == "Quay con trỏ")
            .count(),
        1
    );
    assert!(!all.iter().any(|t| t == "Giữ nguồn sau khi xuất"));
    for label in [
        "Độ mượt",
        "Tốc độ nguồn",
        "Chất lượng nhanh",
        "Ghi trung gian",
        "Âm thanh",
        "Đầu ra",
        "+ Thêm đầu ra",
        "Nâng cao",
    ] {
        assert!(all.iter().any(|t| t == label), "missing {label}");
    }
    assert!(!all.iter().any(|t| t == "Giữ nguồn sau khi xuất"));

    s.settings_jump = Some(SettingsJump {
        section: SettingsSection::VideoAdvanced,
        anchor: "video.advanced",
    });
    frame(&ctx, &mut s, vec![]);
    let after = collect_scrolled_texts(&ctx, &mut s, 4);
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
    let base = s.prefs.export.draft.clone();
    s.prefs.export.draft.outputs.push(second);
    s.video_draft_base = Some(base);
    let bar = scroll_until(&ctx, &mut s, "Thay đổi xuất chưa áp dụng");
    assert!(bar.height() > 0.);

    let edit_btn = scroll_until(&ctx, &mut s, "Sửa").center();
    let cmd = click_at(&ctx, &mut s, edit_btn);
    assert!(matches!(cmd, Some(Command::OpenExportOutput(0))));

    let del_btn = scroll_until(&ctx, &mut s, "Xóa").center();
    let _ = click_at(&ctx, &mut s, del_btn);
    assert_eq!(s.prefs.export.draft.outputs.len(), 1);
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

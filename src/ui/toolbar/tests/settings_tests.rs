use super::*;

#[test]
fn settings_menu_drills_in_and_back() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.panel(Panel::Settings);
    let row = scroll_until(&ctx, &mut s, "Khởi động cùng Windows").center();
    click_at(&ctx, &mut s, row);
    assert!(s.prefs.startup);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let row = text_rect(&out, "Chụp ảnh").center();
    click_at(&ctx, &mut s, row);
    assert_eq!(s.group, 1);
    assert_eq!(s.panel, Panel::Settings);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).iter().any(|t| t.contains("Tự lưu")));
}
#[test]
fn settings_header_title_omits_app_name() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.panel(Panel::Settings);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Cài đặt"));
    assert!(!all.iter().any(|t| t.contains("Cài đặt rust-shot")));
}
#[test]
fn settings_search_keeps_sidebar_visible() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.panel(Panel::Settings);
    s.settings_search = "chủ đề".into();
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Chụp ảnh"));
    assert!(all.iter().any(|t| t == "Chủ đề"));
    assert!(all.iter().any(|t| t == "Chung"));
}
#[test]
fn settings_menu_order_matches_spec5() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.panel(Panel::Settings);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let labels = [
        "Chung",
        "Chụp ảnh",
        "Quay video",
        "Nơi lưu",
        "Phím tắt",
        "Thông báo",
        "Giới thiệu",
    ];
    for pair in labels.windows(2) {
        let a = text_rect(&out, pair[0]);
        let b = text_rect(&out, pair[1]);
        assert!(a.min.y < b.min.y, "{} must be above {}", pair[0], pair[1]);
    }
    assert!(texts(&out).iter().any(|t| t == "Giao diện"));
}

fn texts_after_scroll(ctx: &Context, s: &mut State) -> Vec<String> {
    let mut all = Vec::new();
    frame(ctx, s, vec![Event::PointerMoved(pos2(300., 300.))]);
    for _ in 0..10 {
        let (out, _) = frame(
            ctx,
            s,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., -240.),
                modifiers: Modifiers::NONE,
            }],
        );
        all.extend(texts(&out));
    }
    all
}
#[test]
fn merged_general_keeps_basic_nav_toggles_without_nav_size() {
    for lang in [Language::Vi, Language::En] {
        let ctx = Context::default();
        setup(&ctx);
        let mut s = State::default();
        s.prefs.lang = lang;
        s.prefs.reduce_motion = true;
        s.panel(Panel::Settings);
        s.group = 0;
        let (out, _) = frame(&ctx, &mut s, vec![]);
        let mut all = texts(&out);
        all.extend(texts_after_scroll(&ctx, &mut s));
        let labels: &[&str] = if lang == Language::Vi {
            &[
                "Chủ đề",
                "Loại chữ",
                "Tự thu gọn",
                "Ghim mở rộng",
                "Khi đóng cửa sổ",
            ]
        } else {
            &[
                "Theme",
                "Font",
                "Auto collapse",
                "Keep expanded",
                "When closing",
            ]
        };
        for label in labels {
            assert!(all.iter().any(|t| t == label), "missing {label}: {all:?}");
        }
        assert!(!all.iter().any(|t| t == "Kích thước NAV" || t == "NAV size"));
    }
}
#[test]
fn shortcuts_capture_group_is_shortcuts_page_not_about() {
    let hits = options::search_hits("phim tat", true);
    assert!(hits
        .iter()
        .any(|hit| hit.page == SHORTCUTS_GROUP && hit.title == "Phím tắt"));
    assert_eq!(options::PAGE_COUNT, 7);
    assert_ne!(SHORTCUTS_GROUP, options::PAGE_COUNT - 1);
}
#[test]
fn selection_scope_states_match_spec2() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        selection: Region::between((0, 0), (340, 250)),
        ..Default::default()
    };
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.dragging = true;
    let (out, cmd) = frame(&ctx, &mut s, vec![]);
    assert!(cmd.is_none());
    assert!(texts(&out).iter().any(|t| t == "Ảnh"));
    assert!(!s.can_start());
    assert!(!texts(&out).iter().any(|t| t == "340 × 250"));
    s.dragging = false;
    assert!(s.can_start());
    let (out, cmd) = frame(&ctx, &mut s, vec![]);
    assert!(cmd.is_none());
    assert!(!texts(&out).iter().any(|t| t == "340 × 250"));
    s.panel(Panel::Scope);
    assert_eq!(s.scope_kind, ScopeKind::Region);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    for row in ["Chọn vùng", "Cửa sổ", "Toàn màn hình", "Vùng gần nhất"] {
        assert!(texts(&out).iter().any(|t| t == row), "missing row {row}");
    }
    let multi = panels::platform_monitors().len() >= 2;
    assert_eq!(texts(&out).iter().any(|t| t == "Chọn màn hình"), multi);
    assert!(
        texts(&out)
            .iter()
            .any(|t| t == "Kéo chuột để xác định vùng."),
        "missing row description"
    );
    let row = text_rect(&out, "Toàn màn hình").center();
    let cmd = click_at(&ctx, &mut s, row);
    assert!(matches!(cmd, Some(Command::Select(_))));
    assert_eq!(s.scope_kind, ScopeKind::Screen);
}
#[test]
fn recent_scope_row_selects_last_area() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((10, 10), (310, 210)).unwrap();
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.prefs.area = Some(area);
    s.panel(Panel::Scope);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let row = text_rect(&out, "Vùng gần nhất").center();
    let cmd = click_at(&ctx, &mut s, row);
    assert!(matches!(cmd, Some(Command::Select(r)) if r == area));
    assert_eq!(s.scope_kind, ScopeKind::Recent);
    let mut s2 = State::default();
    s2.prefs.lang = Language::Vi;
    s2.prefs.reduce_motion = true;
    s2.panel(Panel::Scope);
    let (out, _) = frame(&ctx, &mut s2, vec![]);
    let row = text_rect(&out, "Vùng gần nhất").center();
    let cmd = click_at(&ctx, &mut s2, row);
    assert!(cmd.is_none());
    assert_eq!(s2.panel, Panel::Scope);
}
#[test]
fn remember_flag_migrates_to_split_switches() {
    let dir = std::env::temp_dir().join(format!("rust-shot-recall-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("preferences.json"), "{\"remember\":false}").unwrap();
    let _env = crate::core::export::env_lock();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let p = Preferences::load();
    drop(_cfg);
    drop(_env);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!p.remember_position && !p.remember_area);
}
#[test]
fn more_keeps_last_command_inside_panel_in_both_languages() {
    for lang in [Language::Vi, Language::En] {
        for narrow in [true, false] {
            let ctx = Context::default();
            setup(&ctx);
            let mut a = State {
                panel: Panel::More,
                narrow,
                ..Default::default()
            };
            a.prefs.lang = lang;
            a.prefs.reduce_motion = true;
            let t = lang.text();
            frame(&ctx, &mut a, vec![]);
            let (out, _) = frame(&ctx, &mut a, vec![]);
            let row = text_rect(&out, t.quit);
            assert!(row.bottom() <= 60. + a.dimensions(&ctx, 850.).1 - 8.);
            assert!(matches!(
                click_at(&ctx, &mut a, row.center()),
                Some(Command::Quit)
            ));
        }
    }
}
#[test]
fn window_list_preserves_scope_until_commit_and_handles_empty() {
    let ctx = Context::default();
    setup(&ctx);
    let mut a = State {
        panel: Panel::Scope,
        ..Default::default()
    };
    a.prefs.lang = Language::Vi;
    a.prefs.reduce_motion = true;
    let (out, _) = frame(&ctx, &mut a, vec![]);
    click_at(&ctx, &mut a, text_rect(&out, "Cửa sổ").center());
    assert_eq!(a.scope_sub, Some(ScopeKind::Window));
    assert_eq!(a.scope_kind, ScopeKind::Region);
    let (out, _) = frame(&ctx, &mut a, vec![]);
    assert!(texts(&out).iter().any(|t| t.contains("Không có cửa sổ")));
    click_at(&ctx, &mut a, text_rect(&out, "Cửa sổ").center());
    assert!(a.scope_sub.is_none());
    a.scope_sub = Some(ScopeKind::Window);
    let r = Region::between((-200, 30), (0, 200)).unwrap();
    a.windows.push(("Tiếng Việt và cửa sổ dài ".repeat(30), r));
    let (out, _) = frame(&ctx, &mut a, vec![]);
    let title = out
        .shapes
        .iter()
        .find_map(|sh| match &sh.shape {
            Shape::Text(t) if t.galley.text().starts_with("Tiếng Việt") => Some(t),
            _ => None,
        })
        .unwrap();
    assert!(title.galley.elided);
    assert!(title.pos.x + title.galley.size().x < a.panel_width());
    assert!(
        matches!(click_at(&ctx,&mut a,title.pos+vec2(8.,8.)),Some(Command::Select(area)) if area==r)
    );
    assert_eq!(a.scope_kind, ScopeKind::Window);
}

#[test]
fn about_shows_installed_version_channel_and_opens_update_panel() {
    use crate::core::update::{PackageIdentity, UpdateStatus, UpdateUi, Version4};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Settings;
    s.group = 6;
    s.update = UpdateUi {
        channel: Some(crate::core::update::ChannelKind::Beta),
        installed: Some(PackageIdentity {
            name: "TinhSsc.RustShot.Beta".into(),
            version: Version4::parse("0.3.0.4").unwrap(),
            architecture: "x64".into(),
        }),
        status: UpdateStatus::Available(Version4::parse("0.3.0.5").unwrap()),
        ..Default::default()
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "v0.3.0.4 · Beta"), "{all:?}");
    assert!(
        all.iter().any(|t| t.contains("Update available: 0.3.0.5")),
        "{all:?}"
    );
    let button = text_rect(&out, "Update").center();
    click_at(&ctx, &mut s, button);
    assert_eq!(s.panel, Panel::Update);
    assert!(s.update_from_about);
}

#[test]
fn about_shows_check_error_and_has_no_hide_or_quit_buttons() {
    use crate::core::update::{UpdateError, UpdateStatus, UpdateUi};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Settings;
    s.group = 6;
    s.update = UpdateUi {
        status: UpdateStatus::Failed(UpdateError::Network),
        ..Default::default()
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(texts_after_scroll(&ctx, &mut s));
    assert!(
        all.iter()
            .any(|t| t.contains("Could not check for updates: No network connection.")),
        "{all:?}"
    );
    assert!(!all.iter().any(|t| t == "Hide to tray"), "{all:?}");
    assert!(!all.iter().any(|t| t == "Quit app"), "{all:?}");
    assert!(all.iter().any(|t| t == "Technical info"), "{all:?}");
    assert!(!all.iter().any(|t| t == "Copy diagnostics"), "{all:?}");
}

#[test]
fn about_lists_support_links_and_license() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Settings;
    s.group = 6;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(texts_after_scroll(&ctx, &mut s));
    for label in [
        "Software update",
        "Information and support",
        "User guide",
        "GitHub source",
        "Release history",
        "Report an issue",
        "License",
        "GPL-3.0-only",
    ] {
        assert!(all.iter().any(|t| t == label), "missing {label}: {all:?}");
    }
    let guide = scroll_until(&ctx, &mut s, "User guide").center();
    let cmd = click_at(&ctx, &mut s, guide);
    assert!(matches!(cmd, Some(Command::OpenUrl(url)) if url.contains("user-guide")));
}
#[test]
fn about_advanced_exposes_logs_diagnostics_and_technical_info_when_opened() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::Vi;
    s.panel = Panel::Settings;
    s.group = 6;
    s.settings_jump = Some(SettingsJump {
        section: SettingsSection::AboutAdvanced,
        anchor: "about.advanced",
    });
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let mut all = texts(&out);
    all.extend(texts_after_scroll(&ctx, &mut s));
    for label in [
        "Thư mục log",
        "Sao chép thông tin chẩn đoán",
        "Thông tin kỹ thuật",
        "Phiên bản Windows",
        "Kiến trúc",
        "Đường dẫn dữ liệu",
    ] {
        assert!(
            all.iter().any(|t| t.contains(label)),
            "missing {label}: {all:?}"
        );
    }
}

#[test]
fn about_copy_diagnostics_emits_copy_text_command() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Settings;
    s.group = 6;
    s.settings_jump = Some(SettingsJump {
        section: SettingsSection::AboutAdvanced,
        anchor: "about.advanced",
    });
    let _ = frame(&ctx, &mut s, vec![]);
    let copy = scroll_until(&ctx, &mut s, "Copy").center();
    let cmd = click_at(&ctx, &mut s, copy);
    match cmd {
        Some(Command::CopyText(text)) => {
            assert!(text.contains("rust-shot v"), "{text}");
            assert!(text.contains("Windows version:"), "{text}");
            assert!(text.contains("Architecture:"), "{text}");
            assert!(text.contains("Data path:"), "{text}");
        }
        _ => panic!("expected CopyText command"),
    }
}

#[test]
fn settings_groups_and_keyboard_fields_follow_both_themes() {
    for dark in [false, true] {
        let ctx = Context::default();
        setup(&ctx);
        ctx.set_theme(if dark {
            ThemePreference::Dark
        } else {
            ThemePreference::Light
        });
        let mut a = State {
            panel: Panel::Settings,
            ..Default::default()
        };
        a.prefs.lang = Language::Vi;
        a.prefs.reduce_motion = true;
        let descriptions = [
            "Khởi động, đóng cửa sổ, giao diện và thông báo.",
            "Định dạng, tự lưu, sao chép và hẹn giờ chụp.",
            "Chất lượng, tốc độ khung hình, âm thanh và xuất video.",
            "Thư mục, mẫu tên tệp và dữ liệu tạm.",
            "Bật/tắt và đổi phím tắt toàn cục.",
            "Thông tin về ứng dụng.",
            "Thông báo và âm báo hệ thống.",
        ];
        for group in 0..options::PAGE_COUNT {
            a.group = group;
            let (out, _) = frame(&ctx, &mut a, vec![]);
            let all = texts(&out);
            assert!(
                !all.iter().any(|t| t == descriptions[group]),
                "page header description should be removed: {}",
                descriptions[group]
            );
            if group == 0 {
                assert!(!all.iter().any(|t| t == "Cài đặt chung"));
                let mut all = all;
                all.extend(texts_after_scroll(&ctx, &mut a));
                for label in ["Chủ đề", "Loại chữ", "Ghim mở rộng", "Khi đóng cửa sổ"]
                {
                    assert!(
                        all.iter().any(|t| t == label),
                        "missing {label} in merged general page"
                    );
                }
                assert!(!all.iter().any(|t| t == "Kích thước NAV"));
            }
            let p = theme::palette(dark);
            assert!(out.shapes.iter().any(
                |sh| matches!(&sh.shape,Shape::Rect(r) if r.rect.width()>550. && r.fill==p.surface)
            ));
        }
    }
}

#[test]
fn panel_dismissal_reverses_and_reduced_motion_skips_it() {
    let ctx = Context::default();
    setup(&ctx);
    let mut a = State {
        panel: Panel::Scope,
        ..Default::default()
    };
    a.prefs.lang = Language::Vi;
    a.prefs.reduce_motion = false;
    a.prefs.motion = crate::settings::preferences::MotionLevel::Full;
    for _ in 0..15 {
        frame(&ctx, &mut a, vec![]);
    }
    a.panel = Panel::None;
    let (out, cmd) = frame(&ctx, &mut a, vec![]);
    assert!(cmd.is_none() && texts(&out).iter().any(|v| v == "Phạm vi"));
    a.panel = Panel::Scope;
    let (out, _) = frame(&ctx, &mut a, vec![]);
    assert_eq!(texts(&out).iter().filter(|v| *v == "Phạm vi").count(), 1);
    a.prefs.reduce_motion = true;
    a.panel = Panel::None;
    let (out, _) = frame(&ctx, &mut a, vec![]);
    assert!(!texts(&out).iter().any(|v| v == "Phạm vi"));
}

#[test]
fn last_file_reveals_only_the_newest_and_recent_resets_filter() {
    let ctx = Context::default();
    setup(&ctx);
    let mut a = State {
        panel: Panel::FolderMenu,
        filter: 2,
        ..Default::default()
    };
    a.prefs.lang = Language::Vi;
    a.prefs.reduce_motion = true;
    let (out, _) = frame(&ctx, &mut a, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Chưa có tệp vừa lưu"));
    a.history = vec!["new.png".into(), "old.mp4".into()];
    let (out, _) = frame(&ctx, &mut a, vec![]);
    let cmd = click_at(&ctx, &mut a, text_rect(&out, "Tệp vừa lưu").center());
    assert!(matches!(cmd,Some(Command::Reveal(file)) if file==a.history[0]));
    a.panel = Panel::FolderMenu;
    let (out, _) = frame(&ctx, &mut a, vec![]);
    click_at(&ctx, &mut a, text_rect(&out, "Tệp gần đây").center());
    assert_eq!((a.panel, a.filter), (Panel::Folders, 0));
}

#[test]
#[allow(clippy::field_reassign_with_default)]
fn auto_fold_requires_three_uninterrupted_idle_seconds() {
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State {
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    s.prefs.auto_fold = true;
    s.update_fold(0., false);
    s.update_fold(2.99, false);
    assert!(!s.folded);
    s.update_fold(3., true);
    s.update_fold(4., false);
    s.update_fold(6., false);
    assert!(!s.folded);
    s.update_fold(7., false);
    assert!(s.folded);
    s.folded = false;
    for i in 0..4 {
        s.prefs.pinned = i == 0;
        s.selecting = i == 1;
        s.panel = if i == 2 { Panel::Settings } else { Panel::None };
        if i == 3 {
            ctl.toggle();
            s.status = Some(ctl.snapshot());
        }
        s.update_fold(10., false);
        s.update_fold(15., false);
        assert!(!s.folded);
    }
}

#[test]
fn icon_visibility_setting_is_searchable_and_translated() {
    let vi = Language::Vi.text();
    let en = Language::En.text();
    assert_eq!(vi.icon_visibility, "Hiển thị biểu tượng");
    assert_eq!(en.icon_visibility, "Show icon");
    for t in [vi, en] {
        assert!(!t.icons_both.is_empty());
        assert!(!t.icons_taskbar.is_empty());
        assert!(!t.icons_tray.is_empty());
        assert!(!t.icons_none.is_empty());
        assert!(!t.icons_both_desc.is_empty());
        assert!(!t.search_icon_visibility.is_empty());
        assert_ne!(t.icon_visibility, t.icons_taskbar);
    }
    for query in ["bieu tuong", "taskbar", "khay"] {
        assert!(options::search_hits(query, true)
            .iter()
            .any(|h| h.anchor == "general.icons" && h.page == 0));
    }
    assert!(options::search_hits("show icon", false)
        .iter()
        .any(|h| h.anchor == "general.icons" && h.page == 0));
    assert_eq!(vi.hide_to_tray, "Chạy ẩn");
    assert_eq!(en.hide_to_tray, "Run hidden");
}

#[test]
fn settings_search_aligns_with_content_when_sidebar_expanded() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = Language::Vi;
    s.prefs.reduce_motion = true;
    s.prefs.sidebar_collapsed = false;
    s.panel(Panel::Settings);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let sidebar = text_rect(&out, "Chung");
    let search = text_rect(&out, "Tìm cài đặt...");
    assert!(
        search.min.x > sidebar.max.x,
        "search bar must start after the sidebar column"
    );
}

#[test]
fn window_choice_commits_hwnd_identity_and_reset_clears_it() {
    let ctx = Context::default();
    setup(&ctx);
    let mut a = State {
        panel: Panel::Scope,
        scope_sub: Some(ScopeKind::Window),
        ..Default::default()
    };
    a.prefs.lang = Language::Vi;
    a.prefs.reduce_motion = true;
    let r = Region::between((-300, 40), (0, 240)).unwrap();
    a.windows.push(("Cửa sổ thử".into(), r));
    a.window_ids.push(9001);
    let (out, _) = frame(&ctx, &mut a, vec![]);
    let title = text_rect(&out, "Cửa sổ thử");
    assert!(
        matches!(click_at(&ctx, &mut a, title.center()), Some(Command::Select(area)) if area == r)
    );
    assert_eq!(a.scope_kind, ScopeKind::Window);
    assert_eq!(a.pending_window, Some(9001));
    a.pending_window = None;
    a.selection_window = Some(9001);
    a.reset_scope();
    assert_eq!(a.selection_window, None);
    assert_eq!(a.pending_window, None);
}

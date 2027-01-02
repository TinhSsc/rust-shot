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
    let hints = crate::platform::tooltips::take_hints(&ctx);
    assert!(
        hints
            .iter()
            .any(|(_, l)| l == "Kéo chuột để xác định vùng."),
        "row descriptions live in tooltips: {hints:?}"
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

include!("settings_tests.rsinc");

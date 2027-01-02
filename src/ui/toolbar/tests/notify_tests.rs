use super::*;
use std::path::PathBuf;
use std::time::Duration;

fn sample(s: &mut State, kind: NoticeKind, title: &str, path: Option<&str>) {
    s.notice_next += 1;
    let id = s.notice_next;
    let total = Duration::from_secs(s.prefs.seconds as u64);
    s.notices.push(Notice {
        id,
        kind,
        rows: Vec::new(),
        title: title.into(),
        message: String::new(),
        error: matches!(kind, NoticeKind::Error | NoticeKind::Warning),
        path: path.map(PathBuf::from),
        image: None,
        created: Instant::now(),
        remaining: total,
        total,
        shown: Duration::ZERO,
        count: 1,
        collapsed: false,
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
    });
}

#[test]
fn shortcut_warning_notice_opens_shortcuts_page() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    s.shortcuts_page = Some(|_, _| None);
    let mut n = notice(
        "Phím tắt cần xử lý",
        "Một số phím tắt đã lưu không đăng ký được.",
        true,
    );
    n.shortcuts = true;
    s.notices.push(n);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let rect = find_text(&out, "Mở Phím tắt").expect("open shortcuts button rendered");
    let cmd = click_at(&ctx, &mut s, rect.center());
    assert!(matches!(cmd, Some(Command::OpenShortcuts)));
}

#[test]
fn notice_priority_picks_data_risk_then_decision_then_warning_then_success() {
    let mut s = State::default();
    sample(&mut s, NoticeKind::Success, "ok", None);
    sample(&mut s, NoticeKind::Warning, "warn", None);
    assert_eq!(s.visible_notice().unwrap().title, "warn");
    sample(&mut s, NoticeKind::Decision, "ask", None);
    assert_eq!(s.visible_notice().unwrap().title, "ask");
    sample(&mut s, NoticeKind::Pending, "photo", None);
    assert_eq!(s.visible_notice().unwrap().title, "photo");
}

#[test]
fn notice_timer_only_counts_when_visible_and_paused_keeps_remaining() {
    let mut s = State::default();
    s.prefs.seconds = 5;
    sample(&mut s, NoticeKind::Success, "ok", None);
    let t0 = Instant::now();
    s.tick_notices(t0, 5, false);
    s.tick_notices(t0 + Duration::from_secs(2), 5, false);
    let left = s.visible_notice().unwrap().remaining;
    assert!(
        left <= Duration::from_secs(3) && left >= Duration::from_secs(2),
        "{left:?}"
    );
    s.tick_notices(t0 + Duration::from_secs(10), 5, true);
    let paused = s.visible_notice().unwrap().remaining;
    assert_eq!(paused, left);
    s.tick_notices(t0 + Duration::from_secs(20), 5, false);
    assert!(s.visible_notice().is_none());
    assert!(s.notices.is_empty());
}

#[test]
fn warnings_collapse_into_bell_after_eight_seconds_and_reopen() {
    let mut s = State::default();
    sample(&mut s, NoticeKind::Warning, "warn", None);
    let t0 = Instant::now();
    s.tick_notices(t0, 5, false);
    s.tick_notices(t0 + Duration::from_secs(7), 5, false);
    assert!(s.visible_notice().is_some());
    s.tick_notices(t0 + Duration::from_secs(9), 5, false);
    assert!(s.visible_notice().is_none());
    assert_eq!(s.bell_count(), 1);
    assert!(s.notice_open());
    s.notices[0].collapsed = false;
    assert!(s.visible_notice().is_some());
}

#[test]
fn changing_notice_seconds_resets_visible_success_timer() {
    let mut s = State::default();
    s.prefs.seconds = 5;
    sample(&mut s, NoticeKind::Success, "ok", None);
    let t0 = Instant::now();
    s.tick_notices(t0, 5, false);
    s.tick_notices(t0 + Duration::from_secs(2), 8, false);
    assert_eq!(
        s.visible_notice().unwrap().remaining,
        Duration::from_secs(8)
    );
}

#[test]
fn turning_off_notices_removes_success_but_keeps_errors() {
    let mut s = State::default();
    sample(&mut s, NoticeKind::Success, "ok", None);
    sample(&mut s, NoticeKind::Error, "err", None);
    s.trim_notices(false);
    assert!(s.notices.iter().all(|n| n.kind != NoticeKind::Success));
    assert!(s.notices.iter().any(|n| n.kind == NoticeKind::Error));
}

#[test]
fn notice_rows_show_profile_meta_middle_ellipsis_links_and_full_tooltip() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    let long = format!("A · {}.mp4", "rat-dai-".repeat(25));
    let path = PathBuf::from("C://Users//Test//Videos//very-long-file-name.mp4");
    let path2 = PathBuf::from("C://Users//Test//Videos//two.mp4");
    s.notice_next = 1;
    s.notices.push(Notice {
        id: 1,
        kind: NoticeKind::Success,
        rows: vec![
            NoticeRow {
                label: long,
                path: Some(path),
                error: None,
                retry: None,
                profile: Some("Video 60 FPS không tiếng".into()),
                meta: Some("12,3 MB · 00:05".into()),
            },
            NoticeRow {
                label: "B · two.mp4".into(),
                path: Some(path2),
                error: None,
                retry: None,
                profile: Some("Tùy chỉnh 30 FPS".into()),
                meta: Some("1,0 MB · 00:05".into()),
            },
        ],
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
        title: "Đã lưu 2 tệp".into(),
        message: "00:05".into(),
        error: false,
        path: None,
        image: None,
        created: Instant::now(),
        remaining: Duration::from_secs(5),
        total: Duration::from_secs(5),
        shown: Duration::ZERO,
        count: 1,
        collapsed: false,
    });
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    let joined = all.join("\n");
    assert!(joined.contains('…'), "{joined}");
    assert!(joined.contains(".mp4"), "{joined}");
    assert!(joined.contains("Video 60 FPS không tiếng"), "{joined}");
    assert!(joined.contains("12,3 MB · 00:05"), "{joined}");
    assert!(all.iter().any(|t| t == "Mở"), "{all:?}");
    assert!(all.iter().any(|t| t == "Mở thư mục"), "{all:?}");
    let name_rect = out
        .shapes
        .iter()
        .find_map(|sh| match &sh.shape {
            Shape::Text(t) => {
                let s: String = t.galley.rows.iter().map(|r| r.text()).collect();
                (s.contains('…')).then(|| t.visual_bounding_rect())
            }
            _ => None,
        })
        .expect("truncated name");
    let status = text_rect(&out, s.prefs.lang.text().flow_saved);
    assert!(
        name_rect.right() <= status.left() + 0.5,
        "name {name_rect:?} overlaps status {status:?}"
    );
}

#[test]
fn notice_row_right_width_reserves_status_links_and_menu() {
    // Trạng thái 44 + Mở 22 + Mở thư mục 76 + nút menu 35 + 4 spacing 32 + biên 8
    let w = panels::row_right_width(true, 44., 22., 76., 15., 10., 8.);
    assert!(w >= 44. + 22. + 76. + 35. + 4. * 8., "{w}");
    // Hàng lỗi không có tệp: chỉ dành chỗ cho nhãn trạng thái.
    assert_eq!(
        panels::row_right_width(false, 44., 0., 0., 15., 10., 8.),
        44.
    );
}

#[test]
fn notice_row_links_stay_inside_card_right_edge() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    s.notice_next = 1;
    s.notices.push(Notice {
        id: 1,
        kind: NoticeKind::Success,
        rows: vec![
            NoticeRow {
                label: "A · 20270103-001453-2-Video1.mp4".into(),
                path: Some(PathBuf::from("C://Videos//20270103-001453-2-Video1.mp4")),
                error: None,
                retry: None,
                profile: Some("Video".into()),
                meta: Some("0,9 MB · 00:43".into()),
            },
            NoticeRow {
                label: "B · rust-shot-20270103-001453-2-2-out1.mp4".into(),
                path: Some(PathBuf::from(
                    "C://Videos//rust-shot-20270103-001453-2-2-out1.mp4",
                )),
                error: None,
                retry: None,
                profile: Some("Tùy chỉnh".into()),
                meta: Some("3,6 MB · 00:43".into()),
            },
        ],
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
        title: "Đã lưu video".into(),
        message: "00:43 · 2 đầu ra".into(),
        error: false,
        path: None,
        image: None,
        created: Instant::now(),
        remaining: Duration::from_secs(5),
        total: Duration::from_secs(5),
        shown: Duration::ZERO,
        count: 1,
        collapsed: false,
    });
    let mut out = None;
    for _ in 0..2 {
        out = Some(frame(&ctx, &mut s, vec![]).0);
    }
    let out = out.expect("frames rendered");
    assert!(
        find_text(&out, "00:43 · 2 đầu ra").is_some(),
        "summary line"
    );
    // Mép phải danh sách: thẻ trừ lề 14px hai bên.
    let bound = s.panel_width() - 14.;
    for label in ["Mở", "Mở thư mục"] {
        let r = text_rect(&out, label);
        assert!(
            r.right() <= bound,
            "{label} {:?} tràn qua mép thẻ (giới hạn {bound})",
            r
        );
    }
}

#[test]
fn recent_files_show_profile_truncated_name_and_missing_state() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-history-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let name = format!("{}.mp4", "rat-dai-".repeat(20));
    let path = dir.join(&name);
    std::fs::write(&path, b"x").unwrap();
    let missing = dir.join("khong-ton-tai.mp4");
    s.history = vec![path.clone(), missing];
    s.sessions = vec![crate::core::session::SessionRecord {
        id: "s".into(),
        at: "01/01 23:00".into(),
        files: vec![crate::core::session::SessionFile {
            name: name.clone(),
            path: path.clone(),
            ok: true,
            profile: Some("YouTube 1080p".into()),
        }],
    }];
    let mut all = String::new();
    for _ in 0..60 {
        let out = ctx.run(
            RawInput {
                screen_rect: Some(rect(0., 0., 400., 600.)),
                ..Default::default()
            },
            |ctx| {
                eframe::egui::CentralPanel::default().show(ctx, |ui| {
                    let _ = crate::ui::toolbar::history::show(ui, &mut s);
                });
            },
        );
        all = texts(&out).join("\n");
        if all.contains("Không tìm thấy") && all.contains("YouTube 1080p") {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(all.contains('…'), "{all}");
    assert!(all.contains(".mp4"), "{all}");
    assert!(all.contains("YouTube 1080p"), "{all}");
    assert!(all.contains("Không tìm thấy"), "{all}");
    assert_eq!(s.history.len(), 2, "missing file stays in history");
    let _ = std::fs::remove_dir_all(&dir);
}

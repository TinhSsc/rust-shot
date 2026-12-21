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
    s.shortcuts_page = Some(crate::features::shortcuts::adapter::page);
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

use super::*;

#[test]
fn camera_and_region_are_independent_even_while_saving() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    ctl.begin();
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.source = Region::between((0, 0), (900, 800));
    for i in 0..3 {
        if i == 1 {
            ctl.toggle();
        } else if i == 2 {
            ctl.stop();
        }
        s.status = Some(ctl.snapshot());
        let (camera, scope) = if i == 2 { (195., 231.) } else { (314., 347.) };
        assert!(matches!(
            click(&ctx, &mut s, camera),
            Some(Command::Snapshot)
        ));
        assert!(matches!(click(&ctx, &mut s, scope), Some(Command::Reset)));
        s.mode = Mode::Photo;
        s.selecting = true;
        s.selection = Region::between((10, 10), (500, 400));
        assert!(matches!(
            click(&ctx, &mut s, camera),
            Some(Command::Snapshot)
        ));
        click(&ctx, &mut s, scope);
        assert_eq!(s.selection, s.source);
        s.processing = true;
        assert!(click(&ctx, &mut s, camera).is_none());
        s.processing = false;
    }
}

#[test]
#[allow(clippy::field_reassign_with_default)]
fn phase_priority_photo_branches() {
    let mut s = State::default();
    s.selecting = true;
    assert_eq!(s.phase(), Phase::Selecting);
    s.notices.push(notice("Đã chụp ảnh", "Đã lưu PNG.", false));
    assert_eq!(s.phase(), Phase::Notice);
    s.processing = true;
    assert_eq!(s.phase(), Phase::Processing);
    s.processing = false;
    s.notices.clear();
    s.selecting = false;
    assert_eq!(s.phase(), Phase::Default);
    s.folded = true;
    assert_eq!(s.phase(), Phase::Default);
}

#[test]
fn completed_region_auto_captures_only_photos() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((10, 20), (410, 320)).unwrap();
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    for narrow in [false, true] {
        s.narrow = narrow;
        for kind in [
            ScopeKind::Region,
            ScopeKind::Window,
            ScopeKind::Monitor,
            ScopeKind::Screen,
            ScopeKind::Recent,
        ] {
            s.scope_kind = kind;
            assert!(s.accept_region(area));
            assert!(!texts(&frame(&ctx, &mut s, vec![]).0)
                .iter()
                .any(|x| x == "Chụp"));
        }
    }
    s.mode = Mode::Video;
    assert!(!s.accept_region(area));
    s.mode = Mode::Photo;
    for stopped in [false, true] {
        s.status = Some(Snapshot {
            elapsed: std::time::Duration::from_secs(84),
            paused: false,
            stopped,
            stage: Default::default(),
        });
        assert!(s.accept_region(area));
        s.processing = true;
        assert!(!s.accept_region(area));
        s.processing = false;
    }
}

#[test]
fn quit_and_reselect_use_result_card_actions() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State {
        panel: Panel::Quit,
        ..Default::default()
    };
    s.prefs.reduce_motion = true;
    assert_eq!(s.panel_width(), 502.);
    assert_eq!(s.dimensions(&ctx, 850.).1, 74.);
    assert!(matches!(
        click_at(&ctx, &mut s, pos2(400., 97.)),
        Some(Command::Exit)
    ));
    click_at(&ctx, &mut s, pos2(478., 97.));
    assert_eq!(s.panel, Panel::None);
    let mut n = notice("Chưa chụp được ảnh", "Cửa sổ đã đóng", true);
    n.retry = Some((Mode::Photo, Region::between((0, 0), (400, 300)).unwrap()));
    s.notices.push(n);
    assert!(matches!(
        click_at(&ctx, &mut s, pos2(400., 97.)),
        Some(Command::Reset)
    ));
    assert!(s.notices.is_empty());
}

#[test]
fn startup_keeps_the_ready_layout_and_blocks_duplicate_starts() {
    let ctx = Context::default();
    setup(&ctx);
    let ctl = crate::core::clock::Control::default();
    let mut s = State {
        mode: Mode::Video,
        selection: Region::between((0, 0), (500, 400)),
        status: Some(ctl.snapshot()),
        ..Default::default()
    };
    assert_eq!(s.target_width(), 538.);
    assert!(click(&ctx, &mut s, 331.).is_none());
    assert!(s.starting());
    ctl.begin();
    s.status = Some(ctl.snapshot());
    assert_eq!(s.target_width(), 434.);
}

#[test]
fn startup_opens_the_saved_mode_ready_to_pick_an_area() {
    for mode in [Mode::Photo, Mode::Video] {
        let area = Region::between((4, 6), (200, 300));
        let prefs = Preferences {
            area,
            remember_area: true,
            mode,
            ..Default::default()
        };
        let s = State::idle(prefs);
        assert_eq!(s.mode, mode);
        assert!(s.selecting && s.selection.is_none());
        assert_eq!(s.prefs.area, area);
    }
}

#[test]
fn hiding_clears_active_selection_but_keeps_recent_area() {
    let area = Region::between((10, 10), (310, 210)).unwrap();
    let mut s = State::default();
    s.prefs.remember_area = true;
    s.selection = Some(area);
    s.source = Some(area);
    s.photo_draft = Some(area);
    s.clear_selection(false);
    assert!(s.selection.is_none());
    assert!(s.source.is_none());
    assert!(s.photo_draft.is_none());
    assert_eq!(s.prefs.area, Some(area));
}

#[test]
fn recent_area_is_not_restored_as_active_selection_or_source() {
    let ctx = Context::default();
    setup(&ctx);
    let area = Region::between((10, 10), (310, 210)).unwrap();
    let mut s = State::default();
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    s.prefs.remember_area = true;
    s.prefs.area = Some(area);
    assert!(s.selection.is_none());
    assert_eq!(s.bar_source(), None);
    s.panel(Panel::Scope);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let row = text_rect(&out, "Vùng gần nhất").center();
    let cmd = click_at(&ctx, &mut s, row);
    assert!(matches!(cmd, Some(Command::Select(r)) if r == area));
}

#[test]
fn reactivation_opens_overlay_without_restoring_a_border_or_changing_mode() {
    for mode in [Mode::Photo, Mode::Video] {
        let area = Region::between((4, 6), (200, 300));
        let mut s = State::idle(Preferences {
            area,
            remember_area: true,
            mode,
            ..Default::default()
        });
        s.panel = Panel::Settings;
        s.folded = true;
        s.selecting = false;
        s.ready();
        assert_eq!(s.mode, mode);
        assert_eq!(s.selection, None);
        assert_eq!(s.prefs.area, area);
        assert!(s.selecting);
        assert!(!s.folded);
        assert_eq!(s.panel, Panel::None);
    }
}

use crate::core::shortcuts::{Binding, Id, Origin};
use crate::features::shortcuts::ui as sc_ui;
use crate::features::shortcuts::ui::{Popover, ScFilter};
use crate::ui::toolbar::tests::{click_at, frame, texts};
use crate::ui::toolbar::{rect, render, setup, Command, Panel, State, HEIGHT};
use eframe::egui::*;

fn ui_ctx(s: &mut State) -> sc_ui::Ctx<'_> {
    sc_ui::Ctx {
        prefs: &mut s.prefs,
        sc: &mut s.sc,
        sc_errors: &s.sc_errors,
    }
}

fn text_rects(out: &FullOutput, want: &str) -> Vec<Rect> {
    out.shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text)
                if text
                    .galley
                    .rows
                    .iter()
                    .map(|r| r.text())
                    .collect::<String>()
                    == want =>
            {
                Some(text.visual_bounding_rect())
            }
            _ => None,
        })
        .collect()
}

fn text_rect_containing(out: &FullOutput, want: &str) -> Rect {
    for shape in &out.shapes {
        if let Shape::Text(text) = &shape.shape {
            let flat: String = text.galley.rows.iter().map(|r| r.text()).collect();
            if flat.contains(want) {
                return text.visual_bounding_rect();
            }
        }
    }
    panic!("text containing {want:?} not rendered");
}

fn open_shortcuts(ctx: &Context, s: &mut State) {
    s.shortcuts_page = Some(crate::features::shortcuts::adapter::page);
    s.panel = Panel::Settings;
    s.group = 4;
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    frame(ctx, s, vec![]);
}

fn click_text(ctx: &Context, s: &mut State, want: &str, nth: usize) {
    let (out, _) = frame(ctx, s, vec![]);
    let rect = text_rects(&out, want)
        .get(nth)
        .copied()
        .unwrap_or_else(|| panic!("text {want:?} #{nth} not rendered"));
    click_at(ctx, s, rect.center());
}

fn key_event(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn frame_polling_keys(
    ctx: &Context,
    state: &mut State,
    events: Vec<Event>,
) -> (FullOutput, Option<Command>) {
    let mut action = None;
    let out = ctx.run(
        RawInput {
            screen_rect: Some(rect(0., 0., 850., 480.)),
            events,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = state.dimensions(ctx, 850.);
            action = render(
                state,
                ctx,
                rect(0., 0., w, HEIGHT),
                (h > 0.).then(|| rect(0., 60., state.panel_width(), h)),
            );
            sc_ui::poll(&mut ui_ctx(state), ctx);
        },
    );
    (out, action)
}

fn mods(ctrl: bool, alt: bool, shift: bool) -> Modifiers {
    Modifiers {
        ctrl,
        alt,
        shift,
        ..Default::default()
    }
}

#[test]
fn shortcut_capture_assigns_esc_cancels_overwrite_and_undo() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);

    click_text(&ctx, &mut s, "Ctrl", 0);
    assert_eq!(s.sc.capture.as_ref().map(|c| c.id), Some(Id::Shot));

    frame_polling_keys(
        &ctx,
        &mut s,
        vec![key_event(Key::Escape, mods(false, false, false))],
    );
    assert!(s.sc.capture.is_none(), "Esc leaves the capture");
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+s")
    );

    click_text(&ctx, &mut s, "Ctrl", 0);
    assert!(s.sc.capture.is_some());
    frame_polling_keys(
        &ctx,
        &mut s,
        vec![key_event(Key::R, mods(true, false, true))],
    );
    match &s.sc.popover {
        Some(Popover::Conflict { id, other, .. }) => {
            assert_eq!((*id, *other), (Id::Shot, Id::Record));
        }
        _ => panic!("expected an internal conflict"),
    }
    let _ = frame(&ctx, &mut s, vec![]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    for label in ["Đi tới", "Ghi đè", "Hủy"] {
        assert!(texts(&out).iter().any(|t| t == label), "missing {label}");
    }

    click_text(&ctx, &mut s, "Ghi đè", 0);
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+r")
    );
    assert_eq!(s.prefs.shortcuts.get(Id::Record).key, None);
    assert!(s.prefs.shortcuts.get(Id::Record).enabled);
    assert!(s.sc.toast.is_some());

    click_text(&ctx, &mut s, "Hoàn tác", 0);
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+s")
    );
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Record),
        Binding::parse("ctrl+shift+r")
    );
}

#[test]
fn shortcut_capture_hook_tracks_modifiers_and_commits() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    click_text(&ctx, &mut s, "Ctrl", 0);
    assert!(s.sc.capture.is_some());
    s.sc.capture.as_mut().unwrap().mods = Default::default();
    crate::platform::keys::push_test_event(0x11, true);
    crate::platform::keys::push_test_event(0x10, true);
    crate::platform::keys::push_test_event(0x51, true);
    let _ = frame_polling_keys(&ctx, &mut s, vec![]);
    assert!(s.sc.capture.is_none());
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+q")
    );
    click_text(&ctx, &mut s, "Ctrl", 0);
    crate::platform::keys::push_test_event(0x1B, true);
    let _ = frame_polling_keys(&ctx, &mut s, vec![]);
    assert!(s.sc.capture.is_none());
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+q")
    );
}

#[test]
fn shortcut_capture_ignores_repeat_and_backspace_clears() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);

    frame(
        &ctx,
        &mut s,
        vec![key_event(Key::Q, mods(true, false, false))],
    );
    sc_ui::start_capture(&mut ui_ctx(&mut s), Id::Shot);
    assert!(s.sc.capture.is_some());
    frame_polling_keys(
        &ctx,
        &mut s,
        vec![key_event(Key::Q, mods(true, false, false))],
    );
    assert!(s.sc.capture.is_some(), "auto-repeat must not commit");
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+s")
    );

    frame_polling_keys(
        &ctx,
        &mut s,
        vec![key_event(Key::Backspace, mods(false, false, false))],
    );
    assert!(s.sc.capture.is_none());
    assert_eq!(s.prefs.shortcuts.get(Id::Shot).key, None);
    assert_eq!(s.prefs.shortcuts.get(Id::Shot).origin, Origin::Custom);
}

#[test]
fn shortcut_capture_stops_on_outside_click_and_focus_loss() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    click_text(&ctx, &mut s, "Ctrl", 0);
    assert!(s.sc.capture.is_some());
    click_at(&ctx, &mut s, pos2(220., 80.));
    assert!(s.sc.capture.is_none(), "clicking outside the row cancels");

    click_text(&ctx, &mut s, "Ctrl", 0);
    assert!(s.sc.capture.is_some());
    let mut viewports = eframe::egui::ViewportIdMap::default();
    viewports.insert(
        eframe::egui::ViewportId::ROOT,
        eframe::egui::ViewportInfo {
            focused: Some(false),
            ..Default::default()
        },
    );
    let (w, h) = s.dimensions(&ctx, 850.);
    let panel_w = s.panel_width();
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(rect(0., 0., 850., 480.)),
            viewports,
            ..Default::default()
        },
        |ctx| {
            render(
                &mut s,
                ctx,
                rect(0., 0., w, HEIGHT),
                (h > 0.).then(|| rect(0., 60., panel_w, h)),
            );
        },
    );
    assert!(s.sc.capture.is_none(), "losing focus cancels the capture");
}

#[test]
fn shortcut_search_matches_both_languages_and_go_to_restores_filters() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);

    s.sc.search = "stop".into();
    assert!(sc_ui::visible(&ui_ctx(&mut s), Id::Stop));
    assert!(!sc_ui::visible(&ui_ctx(&mut s), Id::Shot));
    s.sc.search = "dung quay".into();
    assert!(sc_ui::visible(&ui_ctx(&mut s), Id::Stop));
    s.sc.search = "ctrl shift s".into();
    assert!(sc_ui::visible(&ui_ctx(&mut s), Id::Shot));

    s.sc.search = "xyz".into();
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Không có phím tắt phù hợp"));

    s.sc.search = "xyz".into();
    s.sc.filter = ScFilter::Bound;
    sc_ui::goto(&mut ui_ctx(&mut s), Id::Stop);
    assert_eq!(s.sc.filter, ScFilter::All);
    assert!(s.sc.search.is_empty());
    assert_eq!(s.sc.reveal, Some(Id::Stop));
    assert!(s.sc.saved_filter.is_some());
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(s.sc.reveal.is_none(), "the reveal is consumed");
    assert!(texts(&out).iter().any(|t| t == "Bộ lọc cũ"));
    click_text(&ctx, &mut s, "Bộ lọc cũ", 0);
    assert_eq!(s.sc.search, "xyz");
    assert_eq!(s.sc.filter, ScFilter::Bound);
}

#[test]
fn shortcut_conflict_chip_and_enable_overwrite() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    s.prefs.shortcuts.set(
        Id::Record,
        Some(Binding::parse("ctrl+shift+s").unwrap()),
        Origin::Custom,
    );
    s.prefs.shortcuts.get_mut(Id::Record).enabled = false;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(
        !texts(&out).iter().any(|t| t.contains("xung đột")),
        "a disabled row cannot produce an active conflict"
    );

    let row =
        s.sc.row_rects
            .iter()
            .find(|(id, _)| *id == Id::Record)
            .map(|(_, r)| *r)
            .expect("record row");
    click_at(&ctx, &mut s, pos2(row.right() - 18., row.center().y));
    assert!(!s.prefs.shortcuts.get(Id::Record).enabled);
    assert!(matches!(
        s.sc.popover,
        Some(Popover::Conflict { enable: true, .. })
    ));

    click_text(&ctx, &mut s, "Ghi đè", 0);
    assert!(s.prefs.shortcuts.get(Id::Record).enabled);
    assert_eq!(s.prefs.shortcuts.get(Id::Shot).key, None);
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Record),
        Binding::parse("ctrl+shift+s")
    );

    s.prefs.shortcuts.get_mut(Id::Record).enabled = false;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(!texts(&out).iter().any(|t| t.contains("xung đột")));

    s.prefs.shortcuts.get_mut(Id::Record).enabled = true;
    s.prefs.shortcuts.set(
        Id::Shot,
        Some(Binding::parse("ctrl+shift+s").unwrap()),
        Origin::Custom,
    );
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let chip = text_rect_containing(&out, "1 xung đột");
    click_at(&ctx, &mut s, chip.center());
    assert_eq!(s.sc.filter, ScFilter::Conflict);
}

#[test]
fn retry_flag_is_not_cleared_before_the_transaction_runs() {
    let mut s = State::default();
    s.sc.retry_id = Some(Id::Shot);
    let _ = sc_ui::tick(&mut ui_ctx(&mut s));
    assert_eq!(
        s.sc.retry_id,
        Some(Id::Shot),
        "the failure popover needs it to say the retry also failed"
    );
}

#[test]
fn settings_group_shortcuts_keycaps_fit_in_both_themes() {
    for dark in [false, true] {
        let ctx = Context::default();
        setup(&ctx);
        ctx.set_theme(if dark {
            eframe::egui::ThemePreference::Dark
        } else {
            eframe::egui::ThemePreference::Light
        });
        let mut a = State {
            panel: Panel::Settings,
            shortcuts_page: Some(crate::features::shortcuts::adapter::page),
            ..Default::default()
        };
        a.prefs.lang = crate::i18n::Language::Vi;
        a.prefs.reduce_motion = true;
        a.group = 4;
        let (out, _) = frame(&ctx, &mut a, vec![]);
        let all = texts(&out);
        for chip in ["Ctrl", "Shift", "S", "R", "P", "Space", "Gán phím"] {
            assert!(all.iter().any(|t| t == chip), "missing keycap {chip}");
        }
        for binding in ["Ctrl", "Shift", "S", "R", "P", "Space"] {
            let rect = crate::ui::toolbar::tests::text_rect(&out, binding);
            assert!(rect.right() < a.panel_width() - 8.);
        }
        let first = crate::ui::toolbar::tests::text_rect(&out, "Ctrl");
        assert!(first.left() > 0.);
    }
}

use crate::core::shortcuts::{Binding, Id, Origin};
use crate::features::shortcuts::ui as sc_ui;
use crate::features::shortcuts::ui::Popover;
use crate::ui::toolbar::tests::{click_at, frame, texts};
use crate::ui::toolbar::{setup, Panel, State};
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

#[test]
fn external_conflict_offers_go_to_turn_off_and_change() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    let shot = Binding::parse("ctrl+shift+r").unwrap();
    let record = Binding::parse("ctrl+shift+s").unwrap();
    s.prefs.shortcuts.set(Id::Shot, Some(shot), Origin::Custom);
    s.prefs
        .shortcuts
        .set(Id::Record, Some(record), Origin::Custom);
    s.sc.popover = Some(Popover::External {
        id: Id::Shot,
        staged: Binding::parse("ctrl+shift+s").unwrap(),
        retry: false,
        all: true,
        taken: true,
    });
    let _ = frame(&ctx, &mut s, vec![]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    for label in ["Đi tới", "Tắt phím tắt", "Chọn phím khác", "Hủy"] {
        assert!(texts(&out).iter().any(|t| t == label), "missing {label}");
    }
    click_text(&ctx, &mut s, "Tắt phím tắt", 0);
    assert!(!s.prefs.shortcuts.get(Id::Shot).enabled);
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Shot),
        Binding::parse("ctrl+shift+s")
    );
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Record),
        Binding::parse("ctrl+shift+r")
    );
    assert!(
        s.sc.pending_all,
        "restore all continues after turning one off"
    );
}

#[test]
fn external_go_to_reveals_row_and_pick_another_keeps_restore_all() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    s.sc.popover = Some(Popover::External {
        id: Id::Pause,
        staged: Binding::parse("ctrl+shift+p").unwrap(),
        retry: false,
        all: false,
        taken: false,
    });
    let _ = frame(&ctx, &mut s, vec![]);
    frame(&ctx, &mut s, vec![]);
    click_text(&ctx, &mut s, "Đi tới", 0);
    assert!(s.sc.popover.is_none());
    assert_eq!(s.sc.reveal, Some(Id::Pause));
    assert!(s.sc.highlight.is_some());
    let _ = frame(&ctx, &mut s, vec![]);

    s.sc.popover = Some(Popover::External {
        id: Id::Shot,
        staged: Binding::parse("ctrl+shift+s").unwrap(),
        retry: false,
        all: true,
        taken: false,
    });
    let _ = frame(&ctx, &mut s, vec![]);
    frame(&ctx, &mut s, vec![]);
    click_text(&ctx, &mut s, "Chọn phím khác", 0);
    assert_eq!(s.sc.capture.as_ref().map(|c| c.id), Some(Id::Shot));
    assert!(s.sc.pending_all);
    sc_ui::cancel_capture(&mut ui_ctx(&mut s));
    assert!(!s.sc.pending_all);
}

#[test]
fn external_conflict_can_prioritize_rust_shot() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    let b = Binding::parse("ctrl+shift+d").unwrap();
    s.sc.popover = Some(Popover::External {
        id: Id::Shot,
        staged: b,
        retry: false,
        all: false,
        taken: true,
    });
    let _ = frame(&ctx, &mut s, vec![]);
    frame(&ctx, &mut s, vec![]);
    click_text(&ctx, &mut s, "Ưu tiên Rust Shot", 0);
    assert!(s.prefs.shortcuts.get(Id::Shot).override_windows);
    assert_eq!(s.prefs.shortcuts.binding(Id::Shot), Some(b));
    assert!(s.sc.popover.is_none());
}

#[test]
fn assign_during_restore_all_restores_the_other_actions() {
    let mut s = State::default();
    s.prefs.shortcuts.set(
        Id::Shot,
        Some(Binding::parse("ctrl+shift+r").unwrap()),
        Origin::Custom,
    );
    s.prefs.shortcuts.set(
        Id::Record,
        Some(Binding::parse("ctrl+shift+s").unwrap()),
        Origin::Custom,
    );
    s.sc.pending_all = true;
    let picked = Binding::parse("ctrl+alt+k").unwrap();
    sc_ui::assign_now(&mut ui_ctx(&mut s), Id::Shot, picked);
    assert_eq!(s.prefs.shortcuts.binding(Id::Shot), Some(picked));
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Record),
        Binding::parse("ctrl+shift+r")
    );
    assert_eq!(
        s.prefs.shortcuts.binding(Id::Pause),
        Binding::parse("ctrl+shift+p")
    );
}

#[test]
fn reserved_windows_shortcut_offers_opening_the_windows_page() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    s.sc.popover = Some(Popover::Problem {
        id: Id::Shot,
        staged: Some(Binding::parse("win+shift+s").unwrap()),
        problem: crate::core::shortcuts::Problem::Reserved(
            crate::core::shortcuts::problem::Reserved::System("Win + Shift + S"),
        ),
    });
    let _ = frame(&ctx, &mut s, vec![]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Mở trang Windows"));
    assert_eq!(
        crate::platform::open::settings_uri("Win + Shift + S"),
        "ms-settings:easeofaccess-keyboard"
    );
    assert_eq!(
        crate::platform::open::settings_uri("Alt + Tab"),
        "ms-settings:multitasking"
    );
    assert_eq!(crate::platform::open::settings_uri("other"), "ms-settings:");
}

#[test]
fn reserved_windows_button_opens_the_settings_uri() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    s.sc.popover = Some(Popover::Problem {
        id: Id::Shot,
        staged: Some(Binding::parse("win+shift+s").unwrap()),
        problem: crate::core::shortcuts::Problem::Reserved(
            crate::core::shortcuts::problem::Reserved::System("Win + Shift + S"),
        ),
    });
    let _ = frame(&ctx, &mut s, vec![]);
    let _ = frame(&ctx, &mut s, vec![]);
    let _ = crate::platform::open::take_opened();
    click_text(&ctx, &mut s, "Mở trang Windows", 0);
    assert_eq!(
        crate::platform::open::take_opened(),
        vec!["ms-settings:easeofaccess-keyboard".to_owned()]
    );
    assert!(s.sc.popover.is_none());
}

#[test]
fn windows_conflict_offers_replace_enter_or_skip() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    open_shortcuts(&ctx, &mut s);
    let staged = Binding::parse("win+shift+s").unwrap();
    s.sc.popover = Some(Popover::WindowsConflict {
        id: Id::Shot,
        staged,
        reserved: "Win + Shift + S",
    });
    let _ = frame(&ctx, &mut s, vec![]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Thay thế phím tắt Windows"));
    assert!(all.iter().any(|t| t == "Tự nhập phím khác"));
    assert!(all.iter().any(|t| t == "Bỏ qua"));
    click_text(&ctx, &mut s, "Thay thế phím tắt Windows", 0);
    assert_eq!(s.prefs.shortcuts.binding(Id::Shot), Some(staged));
    assert!(s.prefs.shortcuts.get(Id::Shot).override_windows);
    assert!(s.sc.popover.is_none());
}

#[test]
fn first_run_shortcut_tab_skips_and_marks_done() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.shortcuts_page = Some(crate::features::shortcuts::adapter::page);
    s.prefs.lang = crate::i18n::Language::Vi;
    s.prefs.reduce_motion = true;
    s.panel = Panel::ShortcutSetup;
    let _ = frame(&ctx, &mut s, vec![]);
    let (out, _) = frame(&ctx, &mut s, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Thiết lập phím tắt"));
    click_text(&ctx, &mut s, "Bỏ qua", 0);
    let _ = frame(&ctx, &mut s, vec![]);
    assert!(s.prefs.shortcuts_tour_done);
    assert_eq!(s.panel, Panel::None);
}

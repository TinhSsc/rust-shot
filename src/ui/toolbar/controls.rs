use super::*;
pub(super) mod nav;
use nav::{Nav, NavLayout};

fn platform_describe(ui: &mut Ui, r: Rect, tip: &str) {
    crate::platform::tooltips::describe(ui, r, tip);
}

pub(super) fn row(ui: &mut Ui, a: &mut State, r: Rect, p: &theme::Palette) -> Option<Command> {
    let motion_reduced = a.prefs.reduced_motion();
    let reduce = motion_reduced || !a.prefs.effects.nav;
    if ui
        .interact(r, Id::new("nav-drag"), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::Grab)
        .drag_started_by(PointerButton::Primary)
    {
        a.moving_nav = true;
        a.close_settings();
        a.idle_since = None;
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        crate::ui::repaint::now(ui.ctx());
    }
    if !a.moving_nav && ui.rect_contains_pointer(r) && ui.input(|i| i.pointer.secondary_clicked()) {
        a.panel(Panel::More);
    }
    let mut nav = Nav {
        ui,
        r,
        p,
        reduce,
        motion_reduced,
        static_buttons: motion_reduced || !a.prefs.effects.buttons,
        static_icons: motion_reduced || !a.prefs.effects.icons,
        moving: a.moving_nav,
        row: 0,
        layout: NavLayout::new(r.width(), a.narrow),
    };
    let tip = if a.prefs.on_close == crate::settings::preferences::CloseAction::Quit {
        a.prefs.lang.text().quit
    } else {
        a.prefs.lang.text().hide
    };
    let close = nav.tool("close", r.width() - 23., Icon::Close, tip, false, true, 1.);
    nav.r.max.x -= CLOSE_SLOT;
    nav.layout = NavLayout::new(nav.r.width(), a.narrow);
    let result = match a.nav_row() {
        NavRow::Folded => nav.folded_circle(a),
        NavRow::Recording => nav.recording(a),
        NavRow::Idle => nav.idle(a),
    };
    if close {
        return Some(Command::Close);
    }
    result
}

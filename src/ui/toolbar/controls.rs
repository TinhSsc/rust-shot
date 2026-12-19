use super::*;
mod nav;
use nav::Nav;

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
        a.panel = Panel::None;
        a.scope_sub = None;
        a.section = false;
        a.confirm = None;
        a.idle_since = None;
        ui.ctx().memory_mut(|m| {
            m.close_popup();
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        ui.ctx().data_mut(|d| {
            d.remove::<PanelPaint>(Id::new("panel-paint"));
            d.remove::<(f32, f32, f32)>(Id::new("panel-size"));
        });
        ui.ctx()
            .animate_bool_with_time(Id::new("panel-fade"), false, 0.);
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        crate::ui::repaint::now(ui.ctx());
    }
    if !a.moving_nav && ui.rect_contains_pointer(r) && ui.input(|i| i.pointer.secondary_clicked()) {
        a.panel(Panel::More);
    }
    if a.flash.is_some_and(|f| f.elapsed().as_millis() < 120) {
        ui.painter().rect_stroke(
            r.shrink(1.5),
            24,
            Stroke::new(2.5_f32, p.blue),
            StrokeKind::Inside,
        );
        crate::ui::repaint::now(ui.ctx());
    }
    if a.moving_nav {
        ui.disable();
    }
    let opacity = ui.opacity();
    let mut nav = Nav {
        ui,
        r,
        p,
        reduce,
        static_buttons: motion_reduced || !a.prefs.effects.buttons,
        static_icons: motion_reduced || !a.prefs.effects.icons,
        opacity,
    };
    let tip = if a.prefs.on_close == crate::settings::preferences::CloseAction::Quit {
        a.prefs.lang.text().quit
    } else {
        a.prefs.lang.text().hide
    };
    let close = nav.tool(r.width() - 23., Icon::Close, tip, false, true);
    nav.r.max.x -= CLOSE_SLOT;
    let result = if a.recording_row() {
        nav.recording(a)
    } else {
        nav.idle(a)
    };
    nav.ui.set_opacity(opacity);
    if close {
        if a.prefs.on_close == crate::settings::preferences::CloseAction::Quit {
            return Some(Command::Quit);
        }
        return Some(Command::Hide);
    }
    result
}

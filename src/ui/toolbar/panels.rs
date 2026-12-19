use super::*;
mod menus;
mod notice;
mod scope;
mod settings;
pub(super) use menus::render;
pub(super) use settings::toggle_row;

fn platform_describe(ui: &mut Ui, r: Rect, tip: &str) {
    crate::platform::tooltips::describe(ui, r, tip);
}
pub(crate) fn platform_monitors() -> Vec<Region> {
    crate::platform::overlay::monitors()
}
pub(crate) fn platform_screen() -> Region {
    crate::platform::overlay::screen()
}

pub(crate) fn interactive_row(
    ui: &mut Ui,
    p: &theme::Palette,
    r: Rect,
    text: &str,
    selected: bool,
) -> Response {
    let b = hit(ui, r, text, p);
    let t = ui.ctx().animate_bool_with_time(
        b.id.with(("hover", text)),
        b.hovered() || b.has_focus(),
        ui.style().animation_time,
    );
    if !b.is_pointer_button_down_on() && (selected || t > 0.) {
        ui.painter().rect_filled(
            r.shrink(1.),
            8,
            if selected {
                p.tab_active
            } else {
                p.well.gamma_multiply(t)
            },
        );
    }
    b
}
fn menu_row(ui: &mut Ui, p: &theme::Palette, icon: Icon, text: &str, chevron: bool) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.), Sense::hover());
    let b = interactive_row(ui, p, r, text, false);
    let cy = r.center().y;
    icon.paint(
        ui,
        pos2(r.left() + 18., cy),
        if b.hovered() { p.blue } else { p.muted },
        theme::MENU_ICON,
    );
    label(
        ui,
        pos2(r.left() + 36., cy),
        Align2::LEFT_CENTER,
        text,
        14.,
        p.text,
    );
    if chevron {
        Icon::ChevronRight.paint(ui, pos2(r.right() - 16., cy), p.muted, 14.);
    }
    b.clicked()
}
fn close_row(ui: &mut Ui, title: &str, tip: &str) -> bool {
    let p = theme::panels(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::hover());
    ui.painter().text(
        r.left_center() + vec2(6., 0.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(16.),
        p.text,
    );
    let b = interactive_row(
        ui,
        &p,
        Rect::from_center_size(r.right_center() - vec2(15., 0.), vec2(28., 28.)),
        tip,
        false,
    );
    Icon::Close.paint(
        ui,
        b.rect.center(),
        if b.hovered() { p.text } else { p.muted },
        15.,
    );
    b.clicked()
}

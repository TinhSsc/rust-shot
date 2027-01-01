use super::motion;
use super::*;
mod menus;
mod notice;
mod scope;
mod settings;
mod settings_card;
mod settings_misc;
mod settings_search;
pub(crate) use settings_card::*;
mod update;
pub(super) use menus::render;
pub(crate) use notice::fit_middle;
#[cfg(test)]
pub(crate) use scope::replace_source;
pub(crate) use scope::{area_description, recent_area, source_kind_label};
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
    let t = motion::slide(
        ui,
        b.id.with("hover"),
        b.hovered() || b.has_focus(),
        ui.style().animation_time <= 0.,
    );
    if !b.is_pointer_button_down_on() && (selected || t > 0.) {
        ui.painter().rect_filled(
            r.shrink(1.),
            8,
            if selected {
                p.tab_active.lerp_to_gamma(p.blue, 0.06 * t)
            } else {
                p.well.gamma_multiply(t)
            },
        );
    }
    b
}
pub(crate) fn menu_row(
    ui: &mut Ui,
    p: &theme::Palette,
    icon: Icon,
    text: &str,
    chevron: bool,
) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.), Sense::hover());
    let b = interactive_row(ui, p, r, text, false);
    let cy = r.center().y;
    let instant = ui.style().animation_time <= 0.;
    icon.paint_motion(
        ui,
        b.id,
        pos2(r.left() + 18., cy),
        if b.hovered() { p.blue } else { p.muted },
        theme::MENU_ICON,
        b.hovered(),
        b.clicked(),
        0.,
        instant,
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
        Icon::ChevronRight.paint_motion(
            ui,
            b.id.with("chevron"),
            pos2(r.right() - 16., cy),
            p.muted,
            14.,
            b.hovered(),
            b.clicked(),
            0.,
            instant,
        );
    }
    b.clicked()
}
pub(crate) fn combo(id_salt: impl std::hash::Hash) -> ComboBox {
    ComboBox::from_id_salt(id_salt).icon(|ui, rect, visuals, is_open, _| {
        let icon = if is_open {
            Icon::ChevronUp
        } else {
            Icon::ChevronDown
        };
        let instant = ui.style().animation_time <= 0.;
        let key = (rect.center().x.to_bits(), rect.center().y.to_bits());
        icon.paint_state(
            ui,
            eframe::egui::Id::new(("combo.chevron", key)),
            rect.center(),
            visuals.fg_stroke.color,
            13.,
            instant,
        );
    })
}
pub(crate) fn collapsing(
    id_salt: impl std::hash::Hash,
    header: impl Into<WidgetText>,
    open: Option<bool>,
) -> CollapsingHeader {
    CollapsingHeader::new(header)
        .id_salt(id_salt)
        .default_open(false)
        .open(open)
        .icon(|ui, openness, response| {
            let p = theme::panels(ui);
            let icon = if openness > 0.5 {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            let instant = ui.style().animation_time <= 0.;
            let key = (
                response.rect.center().x.to_bits(),
                response.rect.center().y.to_bits(),
            );
            icon.paint_state(
                ui,
                eframe::egui::Id::new(("collapsing.chevron", key)),
                response.rect.center(),
                if response.hovered() { p.blue } else { p.muted },
                14.,
                instant,
            );
        })
}
pub(crate) fn header_button(
    ui: &mut Ui,
    p: &theme::Palette,
    center: Pos2,
    icon: Icon,
    tip: &str,
) -> bool {
    let b = interactive_row(
        ui,
        p,
        Rect::from_center_size(center, vec2(28., 28.)),
        tip,
        false,
    );
    let instant = ui.style().animation_time <= 0.;
    icon.paint_motion(
        ui,
        b.id,
        b.rect.center(),
        if b.hovered() { p.text } else { p.muted },
        15.,
        b.hovered(),
        b.clicked(),
        0.,
        instant,
    );
    b.clicked()
}
pub(crate) fn close_row_action(
    ui: &mut Ui,
    title: &str,
    tip: &str,
    action: Option<(Icon, &str)>,
) -> (bool, bool) {
    let p = theme::panels(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::hover());
    ui.painter().text(
        r.left_center() + vec2(6., 0.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(16.),
        p.text,
    );
    let close_x = r.right() - 15.;
    let close = header_button(ui, &p, pos2(close_x, r.center().y), Icon::Close, tip);
    let mut action_clicked = false;
    if let Some((icon, action_tip)) = action {
        action_clicked = header_button(ui, &p, pos2(close_x - 32., r.center().y), icon, action_tip);
    }
    (close, action_clicked)
}
fn close_row(ui: &mut Ui, title: &str, tip: &str) -> bool {
    close_row_action(ui, title, tip, None).0
}

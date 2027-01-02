use super::{collapsing, combo, interactive_row};
use crate::ui::toolbar::*;

fn card_body_frame(p: &theme::Palette) -> Frame {
    Frame::new()
        .fill(p.surface.lerp_to_gamma(p.well, 0.32))
        .stroke(Stroke::new(1_f32, p.divider))
        .shadow(p.elevation(4))
        .corner_radius(12.)
        .inner_margin(Margin {
            left: 10,
            right: 10,
            top: 8,
            bottom: 8,
        })
}

/// Right-aligns a row of controls without letting it grow to the remaining
/// height of the enclosing scroll area. A bare `with_layout` at card-body
/// level takes all available height, stretches the card and pushes the next
/// cards below the fold.
pub(crate) fn right_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

pub(crate) fn card_frame<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = theme::panels(ui);
    let out = card_body_frame(&p).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.;
        add(ui)
    });
    ui.add_space(6.);
    out.inner
}

fn card_header(
    ui: &mut Ui,
    tip: &str,
    icon: Icon,
    title: &str,
    modified: bool,
    resettable: bool,
    reset_id: Id,
) -> Rect {
    let p = theme::panels(ui);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::hover());
    let cy = row.center().y;
    icon.paint(ui, pos2(row.left() + 9., cy), p.blue, 16.);
    ui.painter().text(
        pos2(row.left() + 24., cy),
        Align2::LEFT_CENTER,
        title,
        theme::strong(14.),
        p.text,
    );
    let mut right = row.right() - 2.;
    if resettable && modified {
        let rr = Rect::from_center_size(pos2(right - 12., cy), vec2(24., 24.));
        right = rr.left() - 4.;
        let b = interactive_row(ui, &p, rr, tip, false);
        Icon::Reset.paint(
            ui,
            rr.center(),
            if b.hovered() { p.blue } else { p.muted },
            14.,
        );
        if b.clicked() {
            ui.data_mut(|d| d.insert_temp(reset_id, true));
        }
    }
    if modified {
        ui.painter().circle_filled(pos2(right - 6., cy), 3., p.blue);
    }
    ui.painter().hline(
        row.x_range(),
        row.bottom() + 2.,
        Stroke::new(1_f32, p.divider),
    );
    ui.add_space(4.);
    row
}

fn reset_confirm_row(ui: &mut Ui, vi: bool, reset_id: Id) -> bool {
    let p = theme::panels(ui);
    let t = crate::i18n::text(vi);
    let mut confirmed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t.reset_section_confirm)
                .size(11.5)
                .color(p.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(t.reset_2).clicked() {
                confirmed = true;
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
            if ui.button(t.cancel_2).clicked() {
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
        });
    });
    confirmed
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn section_card<R>(
    ui: &mut Ui,
    vi: bool,
    icon: Icon,
    title: &str,
    anchor: Option<&'static str>,
    modified: bool,
    resettable: bool,
    body: impl FnOnce(&mut Ui) -> R,
) -> bool {
    let p = theme::panels(ui);
    let reset_id = Id::new(("settings-card-reset", title, icon));
    let out = card_body_frame(&p).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.;
        let header = card_header(
            ui,
            crate::i18n::text(vi).reset_section,
            icon,
            title,
            modified,
            resettable,
            reset_id,
        );
        let inner = body(ui);
        let mut confirmed = false;
        if ui.data(|d| d.get_temp::<bool>(reset_id).unwrap_or(false)) {
            ui.add_space(4.);
            confirmed = reset_confirm_row(ui, vi, reset_id);
        }
        (inner, confirmed, header)
    });
    if let Some(name) = anchor {
        super::super::options::scroll_target(ui, name, out.inner.2);
    }
    ui.add_space(6.);
    out.inner.1
}

pub(crate) fn collapsible_card(
    ui: &mut Ui,
    id_salt: &'static str,
    title: &str,
    anchor: &'static str,
    open: Option<bool>,
    body: impl FnOnce(&mut Ui),
) {
    let p = theme::panels(ui);
    let out = card_body_frame(&p).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.;
        collapsing(
            id_salt,
            RichText::new(title).size(13.).strong().color(p.text),
            open,
        )
        .show(ui, body)
    });
    super::super::options::scroll_target(ui, anchor, out.inner.header_response.rect);
    ui.add_space(6.);
}

pub(crate) fn combo_row<T: Clone + PartialEq>(
    ui: &mut Ui,
    id_salt: &'static str,
    text: &str,
    value: &mut T,
    width: f32,
    items: Vec<(T, String)>,
) {
    ui.horizontal(|ui| {
        ui.label(text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let selected = items
                .iter()
                .find(|(v, _)| v == value)
                .map(|(_, l)| l.as_str())
                .unwrap_or("");
            combo(id_salt)
                .selected_text(selected)
                .width(width)
                .show_ui(ui, |ui| {
                    for (v, label) in &items {
                        ui.selectable_value(value, v.clone(), label.as_str());
                    }
                });
        });
    });
}

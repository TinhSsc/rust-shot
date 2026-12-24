use super::*;

pub(crate) const ROW_H: f32 = 44.;
pub(crate) const CAP_W: f32 = 126.;
pub(crate) const BTN: f32 = 24.;
pub(crate) const SW_W: f32 = 32.;
pub(crate) const SW_H: f32 = 18.;

pub(crate) fn chip_width(ui: &Ui, p: &theme::Palette, text: &str) -> f32 {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(11.), p.text);
    (galley.size().x + 14.).max(26.)
}

pub(crate) fn paint_caps(
    ui: &Ui,
    p: &theme::Palette,
    area: Rect,
    chips: &[String],
    border: Option<Color32>,
    fade: f32,
) {
    let tint = |c: Color32| if fade < 1. { c.gamma_multiply(fade) } else { c };
    let mut x = area.left() + 2.;
    for chip in chips {
        let w = chip_width(ui, p, chip);
        if x + w > area.right() - 2. {
            break;
        }
        let r = Rect::from_min_size(pos2(x, area.center().y - 13.), vec2(w, 26.));
        ui.painter().rect(
            r,
            6,
            tint(p.well),
            Stroke::new(1_f32, tint(p.edge)),
            StrokeKind::Inside,
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            chip,
            FontId::proportional(11.),
            tint(p.text),
        );
        x += w + 4.;
    }
    if let Some(color) = border {
        ui.painter().rect_stroke(
            area.shrink(1.),
            8,
            Stroke::new(1.5_f32, color),
            StrokeKind::Inside,
        );
    }
}

pub(crate) fn dashed(ui: &Ui, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1_f32, color);
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    for pair in corners.windows(2) {
        ui.painter()
            .extend(Shape::dashed_line(pair, stroke, 3., 3.));
    }
}

pub(crate) fn empty_cap(
    ui: &Ui,
    p: &theme::Palette,
    area: Rect,
    label: &str,
    hover: bool,
    fade: f32,
) {
    let tint = |c: Color32| if fade < 1. { c.gamma_multiply(fade) } else { c };
    let r = area.shrink(1.);
    let accent = if hover { p.blue } else { p.edge };
    dashed(ui, r, tint(accent));
    let fg = tint(if hover { p.blue } else { p.muted });
    Icon::Plus.paint_motion(
        ui,
        eframe::egui::Id::new(("shortcut.empty.plus", r.left().to_bits(), r.top().to_bits())),
        pos2(r.left() + 12., r.center().y),
        fg,
        11.,
        hover,
        false,
        0.,
        ui.style().animation_time <= 0.,
    );
    ui.painter().text(
        pos2(r.left() + 22., r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        fg,
    );
}

pub(crate) fn switch(ui: &Ui, p: &theme::Palette, r: Rect, on: bool, t: f32) {
    let track = Rect::from_center_size(r.center(), vec2(SW_W, SW_H));
    ui.painter()
        .rect_filled(track, 9, if on { p.blue } else { p.muted });
    ui.painter().circle_filled(
        pos2(track.left() + 9. + (SW_W - 18.) * t, track.center().y),
        7.,
        p.toggle_knob,
    );
}

pub(crate) fn row_status(a: &Ctx, p: &theme::Palette, id: Id) -> Option<(String, Color32)> {
    let item = a.prefs.shortcuts.get(id);
    if !item.enabled {
        return Some((a.prefs.lang.text().off.to_owned(), p.muted));
    }
    if let Some(error) = registration_error(a, id) {
        return Some((error, p.danger));
    }
    if let Some(other) = conflict::conflicting(&a.prefs.shortcuts)
        .contains(&id)
        .then(|| {
            Id::ALL
                .into_iter()
                .find(|other| *other != id && a.prefs.shortcuts.get(*other).key == item.key)
        })
        .flatten()
    {
        return Some((
            format!("{} {}", a.prefs.lang.text().same_as, action_name(a, other)),
            p.warning,
        ));
    }
    if item.override_windows {
        return Some((a.prefs.lang.text().prioritize_rust_shot.to_owned(), p.blue));
    }
    None
}

pub(crate) fn action_button(
    ui: &mut Ui,
    rect: Rect,
    id: eframe::egui::Id,
    enabled: bool,
    tip: &str,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    ui.interact(rect, id, sense).on_hover_text(tip)
}

pub(crate) fn ctx_time(ui: &Ui) -> f32 {
    ui.ctx().input(|i| i.time) as f32
}

pub(crate) fn title(ui: &mut Ui, p: &theme::Palette, text: &str) {
    ui.horizontal(|ui| {
        Icon::Warning.paint(ui, ui.cursor().min + vec2(8., 8.), p.warning, 14.);
        ui.add_space(20.);
        ui.label(RichText::new(text).font(theme::strong(12.5)).color(p.text));
    });
}

pub(crate) fn title_danger(ui: &mut Ui, p: &theme::Palette, text: &str) {
    ui.horizontal(|ui| {
        Icon::Warning.paint(ui, ui.cursor().min + vec2(8., 8.), p.danger, 14.);
        ui.add_space(20.);
        ui.label(
            RichText::new(text)
                .font(theme::strong(12.5))
                .color(p.danger),
        );
    });
}

pub(crate) fn chips(ui: &mut Ui, p: &theme::Palette, binding: Binding) {
    ui.horizontal(|ui| {
        for chip in binding.chips() {
            let (r, _) =
                ui.allocate_exact_size(vec2(chip_width(ui, p, &chip), 26.), Sense::hover());
            ui.painter()
                .rect(r, 6, p.well, Stroke::new(1_f32, p.edge), StrokeKind::Inside);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                chip,
                FontId::proportional(11.),
                p.text,
            );
        }
    });
    ui.add_space(2.);
}

pub(crate) fn who(ui: &mut Ui, p: &theme::Palette, a: &Ctx, id: Id) {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.), Sense::hover());
    if resp.hovered() {
        ui.painter().rect_filled(r, 7, p.well);
    }
    action_icon(id).paint_motion(
        ui,
        resp.id,
        pos2(r.left() + 14., r.center().y),
        p.muted,
        14.,
        resp.hovered(),
        false,
        0.,
        ui.style().animation_time <= 0.,
    );
    ui.painter().text(
        pos2(r.left() + 28., r.center().y),
        Align2::LEFT_CENTER,
        action_name(a, id),
        FontId::proportional(12.),
        p.text,
    );
}

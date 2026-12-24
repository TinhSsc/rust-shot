use super::*;

pub(crate) fn row_highlight(ui: &mut Ui, a: &Ctx, p: &theme::Palette, id: Id, r: Rect) {
    if let Some((hl, at)) = a.sc.highlight {
        if hl == id {
            let t = at.elapsed().as_secs_f32() / 1.8;
            let fade = if a.prefs.reduced_motion() {
                1.
            } else {
                (1. - t).clamp(0., 1.)
            };
            ui.painter()
                .rect_filled(r.shrink(1.), 8, p.tab_active.gamma_multiply(fade));
            crate::ui::repaint::now(ui.ctx());
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn row_label(
    ui: &mut Ui,
    a: &Ctx,
    p: &theme::Palette,
    id: Id,
    r: Rect,
    cy: f32,
    name_area: Rect,
    name: &str,
    hovered: bool,
) {
    let item = a.prefs.shortcuts.get(id);
    let icon_color = if !item.enabled {
        p.muted.gamma_multiply(0.55)
    } else if hovered {
        p.blue
    } else {
        p.muted
    };
    action_icon(id).paint_motion(
        ui,
        eframe::egui::Id::new(("shortcut.row.icon", r.left().to_bits(), r.top().to_bits())),
        pos2(r.left() + 10., cy),
        icon_color,
        15.,
        hovered,
        false,
        0.,
        ui.style().animation_time <= 0.,
    );

    let dim = |c: Color32| {
        if item.enabled {
            c
        } else {
            c.gamma_multiply(0.55)
        }
    };
    let status = row_status(a, p, id);
    let name_y = if status.is_some() { cy - 7. } else { cy };
    let mut job = eframe::egui::text::LayoutJob::simple_singleline(
        name.to_owned(),
        theme::strong(13.),
        dim(p.text),
    );
    job.wrap = eframe::egui::text::TextWrapping::truncate_at_width(name_area.width().max(1.));
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .galley(pos2(name_area.left(), name_y - 7.), galley, dim(p.text));
    if let Some((text, color)) = status {
        let warn = color == p.warning || color == p.danger;
        let text_left = if warn {
            Icon::Warning.paint(ui, pos2(name_area.left() + 5., cy + 7.), dim(color), 11.);
            name_area.left() + 14.
        } else {
            name_area.left()
        };
        let width = (name_area.right() - text_left).max(1.);
        let mut job = eframe::egui::text::LayoutJob::simple_singleline(
            text,
            FontId::proportional(11.),
            dim(color),
        );
        job.wrap = eframe::egui::text::TextWrapping::truncate_at_width(width);
        let galley = ui.painter().layout_job(job);
        ui.painter()
            .galley(pos2(text_left, cy + 1.), galley, dim(color));
    }
}

pub(crate) fn row_caps(
    ui: &mut Ui,
    a: &Ctx,
    p: &theme::Palette,
    id: Id,
    cap_area: Rect,
    cap_hovered: bool,
) {
    let item = a.prefs.shortcuts.get(id);
    let item_binding = item.binding();
    let conflicting = conflict::conflicting(&a.prefs.shortcuts).contains(&id);
    if let Some(cap_state) = a.sc.capture.as_ref().filter(|c| c.id == id) {
        paint_capture_box(ui, a, p, cap_area, cap_state);
    } else if let Some(binding) = item_binding {
        let border = if conflicting && item.enabled {
            Some(p.warning)
        } else {
            None
        };
        if cap_hovered {
            ui.painter().rect_filled(cap_area, 8, p.well);
        }
        paint_caps(
            ui,
            p,
            cap_area,
            &binding.chips(),
            border,
            if item.enabled { 1. } else { 0.55 },
        );
    } else {
        empty_cap(
            ui,
            p,
            cap_area,
            a.prefs.lang.text().assign_key,
            cap_hovered,
            if item.enabled { 1. } else { 0.55 },
        );
    }
}

pub(crate) fn paint_capture_box(
    ui: &mut Ui,
    a: &Ctx,
    p: &theme::Palette,
    cap_area: Rect,
    cap_state: &crate::features::shortcuts::ui::Capture,
) {
    let cy = cap_area.center().y;
    let chips = cap_state.mods.labels();
    let has_mods = !cap_state.mods.empty();
    let chips: Vec<String> = chips.into_iter().map(str::to_owned).collect();
    let caret_on = !a.prefs.reduced_motion() && (ctx_time(ui) * 2.).fract() > 0.5;
    let border = Some(p.blue);
    ui.painter().rect_filled(cap_area, 8, p.tab_active);
    if has_mods {
        paint_caps(ui, p, cap_area, &chips, border, 1.);
        if caret_on {
            let x =
                cap_area.left() + 2. + chips.iter().map(|c| chip_width(ui, p, c) + 4.).sum::<f32>();
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(x, cy - 8.), vec2(2., 16.)),
                1,
                p.blue,
            );
        }
    } else {
        ui.painter().text(
            cap_area.center(),
            Align2::CENTER_CENTER,
            a.prefs.lang.text().press_combination,
            FontId::proportional(12.),
            p.blue,
        );
        ui.painter().rect_stroke(
            cap_area.shrink(1.),
            8,
            Stroke::new(1.5_f32, p.blue),
            StrokeKind::Inside,
        );
    }
    if has_mods {
        ui.painter().rect_stroke(
            cap_area.shrink(1.),
            8,
            Stroke::new(1.5_f32, p.blue),
            StrokeKind::Inside,
        );
    }
}

pub(crate) fn row_cap_focus(ui: &Ui, p: &theme::Palette, cap_area: Rect, show: bool) {
    if show {
        ui.painter().rect_stroke(
            cap_area.shrink(2.),
            8,
            Stroke::new(1.5_f32, p.focus),
            StrokeKind::Inside,
        );
    }
}

use super::*;

#[derive(Clone, Copy)]
pub(crate) struct RowGeom {
    pub reset_center: Pos2,
    pub clear_center: Pos2,
    pub cap_area: Rect,
    pub name_area: Rect,
    pub sw_rect: Rect,
    pub reset_rect: Rect,
    pub clear_rect: Rect,
}

fn row_geom(r: Rect) -> RowGeom {
    let cy = r.center().y;
    let sw_center = pos2(r.right() - 18., cy);
    let reset_center = pos2(sw_center.x - SW_W / 2. - 6. - BTN / 2. + 2., cy);
    let clear_center = pos2(reset_center.x - BTN - 2., cy);
    let cap_area = Rect::from_min_size(
        pos2(clear_center.x - BTN / 2. - 6. - CAP_W, cy - 14.),
        vec2(CAP_W, 28.),
    );
    let name_area = Rect::from_min_max(
        pos2(r.left() + 26., r.top() + 4.),
        pos2(cap_area.left() - 6., r.bottom() - 4.),
    );
    let sw_rect = Rect::from_center_size(sw_center, vec2(SW_W, SW_H));
    let reset_rect = Rect::from_center_size(reset_center, Vec2::splat(BTN));
    let clear_rect = Rect::from_center_size(clear_center, Vec2::splat(BTN));
    RowGeom {
        reset_center,
        clear_center,
        cap_area,
        name_area,
        sw_rect,
        reset_rect,
        clear_rect,
    }
}

struct RowActions<'a> {
    clear: &'a Response,
    reset: &'a Response,
    tog: &'a Response,
    clear_on: bool,
    reset_on: bool,
}

fn row_buttons(
    ui: &mut Ui,
    a: &Ctx,
    p: &theme::Palette,
    id: Id,
    g: &RowGeom,
    act: &RowActions<'_>,
) {
    let sw_rect = g.sw_rect;
    let RowActions { tog, .. } = act;
    let item = a.prefs.shortcuts.get(id);
    row_clear_reset(ui, a, p, id, g, act);
    let t = ui.ctx().animate_bool_with_time(
        eframe::egui::Id::new(("sc-switch", id.key())),
        item.enabled,
        if a.prefs.reduced_motion() { 0. } else { 0.12 },
    );
    switch(ui, p, sw_rect, item.enabled, t);
    if tog.has_focus() {
        ui.painter().rect_stroke(
            sw_rect.expand(2.),
            11,
            Stroke::new(1.5_f32, p.focus),
            StrokeKind::Inside,
        );
    }
}

fn row_clear_reset(
    ui: &mut Ui,
    a: &Ctx,
    p: &theme::Palette,
    id: Id,
    g: &RowGeom,
    act: &RowActions<'_>,
) {
    let clear_center = g.clear_center;
    let reset_center = g.reset_center;
    let RowActions {
        clear,
        reset,
        clear_on,
        reset_on,
        ..
    } = act;
    let (clear_on, reset_on) = (*clear_on, *reset_on);
    let item = a.prefs.shortcuts.get(id);
    let dim = |c: Color32| {
        if item.enabled {
            c
        } else {
            c.gamma_multiply(0.55)
        }
    };
    for (hit, center, enabled) in [
        (&clear, clear_center, clear_on),
        (&reset, reset_center, reset_on),
    ] {
        let r = Rect::from_center_size(center, Vec2::splat(BTN));
        if enabled && (hit.hovered() || hit.has_focus()) {
            ui.painter().rect_filled(r, 6, p.well);
        }
        if hit.has_focus() {
            ui.painter()
                .rect_stroke(r, 6, Stroke::new(1.5_f32, p.focus), StrokeKind::Inside);
        }
    }
    let clear_color = if item.key.is_some() && item.enabled {
        p.muted
    } else {
        p.muted.gamma_multiply(0.45)
    };
    let reset_color = if a.prefs.shortcuts.is_default(id) {
        p.muted.gamma_multiply(0.45)
    } else {
        dim(p.muted)
    };
    let instant = ui.style().animation_time <= 0.;
    Icon::Close.paint_motion(
        ui,
        clear.id,
        clear_center,
        clear_color,
        14.,
        clear.hovered(),
        clear.clicked(),
        0.,
        instant,
    );
    Icon::Reset.paint_motion(
        ui,
        reset.id,
        reset_center,
        reset_color,
        14.,
        reset.hovered(),
        reset.clicked(),
        0.,
        instant,
    );
}

struct RowParts {
    cap: Response,
    clear: Response,
    reset: Response,
    tog: Response,
    clear_on: bool,
    reset_on: bool,
}

fn row_parts(ui: &mut Ui, a: &Ctx, id: Id, g: &RowGeom) -> RowParts {
    let capturing = a.sc.capture.as_ref().is_some_and(|c| c.id == id);
    let cap_sense = if capturing {
        Sense::hover()
    } else {
        Sense::click()
    };
    let cap = ui
        .interact(
            g.cap_area,
            eframe::egui::Id::new(("sc-cap", id.key())),
            cap_sense,
        )
        .on_hover_text(a.prefs.lang.text().assign_shortcut);
    let item = a.prefs.shortcuts.get(id);
    let (clear_on, reset_on) = (item.key.is_some(), !a.prefs.shortcuts.is_default(id));
    let clear = action_button(
        ui,
        g.clear_rect,
        eframe::egui::Id::new(("sc-clear", id.key())),
        clear_on,
        a.prefs.lang.text().clear_shortcut,
    );
    let reset = action_button(
        ui,
        g.reset_rect,
        eframe::egui::Id::new(("sc-reset", id.key())),
        reset_on,
        a.prefs.lang.text().restore_default,
    );
    let tog = ui
        .interact(
            g.sw_rect,
            eframe::egui::Id::new(("sc-toggle", id.key())),
            Sense::click(),
        )
        .on_hover_text(a.prefs.lang.text().enable_disable_shortcut);
    RowParts {
        cap,
        clear,
        reset,
        tog,
        clear_on,
        reset_on,
    }
}

pub(crate) fn row(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
) -> (Rect, bool, bool, bool, bool) {
    let a = &*a;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
    let name = action_name(a, id);
    let b = crate::ui::toolbar::panels::interactive_row(ui, p, r, name, false);
    let g = row_geom(r);
    let parts = row_parts(ui, a, id, &g);
    let RowGeom {
        cap_area,
        name_area,
        ..
    } = g;
    row_highlight(ui, a, p, id, r);
    row_label(ui, a, p, id, r, r.center().y, name_area, name, b.hovered());
    row_caps(ui, a, p, id, cap_area, parts.cap.hovered());
    row_cap_focus(
        ui,
        p,
        cap_area,
        parts.cap.has_focus() && a.sc.capture.is_none(),
    );
    row_buttons(
        ui,
        a,
        p,
        id,
        &g,
        &RowActions {
            clear: &parts.clear,
            reset: &parts.reset,
            tog: &parts.tog,
            clear_on: parts.clear_on,
            reset_on: parts.reset_on,
        },
    );
    (
        r,
        parts.cap.clicked(),
        parts.clear.clicked(),
        parts.reset.clicked(),
        parts.tog.clicked(),
    )
}

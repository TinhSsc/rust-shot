use super::*;

pub(crate) fn detail_row(
    ui: &mut Ui,
    a: &Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    p: &theme::Palette,
) {
    detail_transform_row(ui, a, ed);
    detail_background_row(ui, a, ed, cmd, p);
}

fn detail_transform_row(ui: &mut Ui, a: &Ctx, ed: &mut EditorState) {
    ui.horizontal_wrapped(|ui| {
        let mut c = ed.draft.comp();
        let mut ox = (c.offset[0] * 100.).round();
        let mut oy = (c.offset[1] * 100.).round();
        let mut z = (c.zoom * 100.).round();
        let mut changed = false;
        ui.label("X");
        changed |= ui
            .add(DragValue::new(&mut ox).speed(0.5).suffix("%"))
            .changed();
        ui.label("Y");
        changed |= ui
            .add(DragValue::new(&mut oy).speed(0.5).suffix("%"))
            .changed();
        ui.label(a.prefs.lang.text().zoom);
        changed |= ui
            .add(DragValue::new(&mut z).speed(1.).suffix("%"))
            .changed();
        if changed {
            c.offset = [
                (ox / 100.).clamp(-100., 100.),
                (oy / 100.).clamp(-100., 100.),
            ];
            c.zoom = clamp_zoom(z / 100.);
            c.layout = FrameLayout::Free;
            ed.draft.set_comp(c);
        }
        ui.checkbox(&mut ed.grid, a.prefs.lang.text().grid);
        ui.checkbox(&mut ed.safe, a.prefs.lang.text().safe);
        let mut snap = ed.draft.comp().snap;
        if ui.checkbox(&mut snap, a.prefs.lang.text().snap_2).changed() {
            let mut c = ed.draft.comp();
            c.snap = snap;
            ed.draft.set_comp(c);
        }
    });
}

fn detail_background_row(
    ui: &mut Ui,
    a: &Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    p: &theme::Palette,
) {
    ui.horizontal_wrapped(|ui| {
        let bg = ed.draft.comp().background;
        match bg {
            Background::Blur { amount } => detail_blur(ui, a, ed, amount),
            Background::Solid { color } => detail_solid(ui, a, ed, color),
            Background::Gradient { a: ca, b: cb } => detail_gradient(ui, a, ed, ca, cb),
            Background::Image { ref path } => detail_image(ui, a, ed, cmd, p, path),
            Background::Transparent => detail_transparent(ui, a, p),
        }
    });
}

fn detail_blur(ui: &mut Ui, a: &Ctx, ed: &mut EditorState, amount: f32) {
    ui.label(a.prefs.lang.text().blur);
    let mut v = amount;
    if ui
        .add(theme::slider(Slider::new(&mut v, 0.0..=35.0)))
        .changed()
    {
        let mut c = ed.draft.comp();
        c.background = Background::Blur { amount: v };
        ed.draft.set_comp(c);
    }
}

fn detail_solid(ui: &mut Ui, a: &Ctx, ed: &mut EditorState, color: [u8; 3]) {
    ui.label(a.prefs.lang.text().colour);
    let mut v = color;
    if ui.color_edit_button_srgb(&mut v).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid { color: v };
        ed.draft.set_comp(c);
    }
    if ui.button(a.prefs.lang.text().black).clicked() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid { color: [0, 0, 0] };
        ed.draft.set_comp(c);
    }
    if ui.button(a.prefs.lang.text().white).clicked() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid {
            color: [255, 255, 255],
        };
        ed.draft.set_comp(c);
    }
}

fn detail_gradient(ui: &mut Ui, a: &Ctx, ed: &mut EditorState, ca: [u8; 3], cb: [u8; 3]) {
    ui.label(a.prefs.lang.text().colour_1);
    let mut x = ca;
    if ui.color_edit_button_srgb(&mut x).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Gradient { a: x, b: cb };
        ed.draft.set_comp(c);
    }
    ui.label(a.prefs.lang.text().colour_2);
    let mut y = cb;
    if ui.color_edit_button_srgb(&mut y).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Gradient { a: ca, b: y };
        ed.draft.set_comp(c);
    }
}

fn detail_image(
    ui: &mut Ui,
    a: &Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    p: &theme::Palette,
    path: &std::path::Path,
) {
    ui.label(
        RichText::new(path.display().to_string())
            .size(11.)
            .color(p.muted),
    );
    if ui.button(a.prefs.lang.text().choose_image).clicked() {
        *cmd = Some(Action::PickExportBackground(ed.index));
    }
}

fn detail_transparent(ui: &mut Ui, a: &Ctx, p: &theme::Palette) {
    ui.label(
        RichText::new(a.prefs.lang.text().real_alpha_only_works_with_webm_vp9)
            .size(11.)
            .color(p.muted),
    );
}

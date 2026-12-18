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
        ui.label(tr(a, "Zoom", "Zoom"));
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
        ui.checkbox(&mut ed.grid, tr(a, "Lưới", "Grid"));
        ui.checkbox(&mut ed.safe, tr(a, "An toàn", "Safe"));
        let mut snap = ed.draft.comp().snap;
        if ui.checkbox(&mut snap, tr(a, "Bắt dính", "Snap")).changed() {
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
    ui.label(tr(a, "Độ mờ", "Blur"));
    let mut v = amount;
    if ui.add(Slider::new(&mut v, 0.0..=35.0)).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Blur { amount: v };
        ed.draft.set_comp(c);
    }
}

fn detail_solid(ui: &mut Ui, a: &Ctx, ed: &mut EditorState, color: [u8; 3]) {
    ui.label(tr(a, "Màu", "Colour"));
    let mut v = color;
    if ui.color_edit_button_srgb(&mut v).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid { color: v };
        ed.draft.set_comp(c);
    }
    if ui.button(tr(a, "Đen", "Black")).clicked() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid { color: [0, 0, 0] };
        ed.draft.set_comp(c);
    }
    if ui.button(tr(a, "Trắng", "White")).clicked() {
        let mut c = ed.draft.comp();
        c.background = Background::Solid {
            color: [255, 255, 255],
        };
        ed.draft.set_comp(c);
    }
}

fn detail_gradient(ui: &mut Ui, a: &Ctx, ed: &mut EditorState, ca: [u8; 3], cb: [u8; 3]) {
    ui.label(tr(a, "Màu 1", "Colour 1"));
    let mut x = ca;
    if ui.color_edit_button_srgb(&mut x).changed() {
        let mut c = ed.draft.comp();
        c.background = Background::Gradient { a: x, b: cb };
        ed.draft.set_comp(c);
    }
    ui.label(tr(a, "Màu 2", "Colour 2"));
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
    if ui.button(tr(a, "Chọn ảnh…", "Choose image…")).clicked() {
        *cmd = Some(Action::PickExportBackground(ed.index));
    }
}

fn detail_transparent(ui: &mut Ui, a: &Ctx, p: &theme::Palette) {
    ui.label(
        RichText::new(tr(
            a,
            "Alpha thật chỉ có ở WebM + VP9.",
            "Real alpha only works with WebM + VP9.",
        ))
        .size(11.)
        .color(p.muted),
    );
}

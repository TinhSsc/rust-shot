use super::*;

pub(crate) struct Stage {
    pub tex: TextureHandle,
    pub src_size: (u32, u32),
    pub out: (u32, u32),
    pub bg_tex: Option<TextureHandle>,
    pub alt: bool,
    pub canvas_h: f32,
    pub left_w: f32,
    pub right_w: f32,
}

pub(crate) fn editor_stage(
    ui: &mut Ui,
    a: &Ctx,
    ed: &mut EditorState,
    wide: bool,
    p: &theme::Palette,
) -> Stage {
    let (tex, src_size) = source_texture(ui, a);
    let out = out_size(&ed.draft, a);
    let bg_tex = match &ed.draft.comp().background {
        Background::Image { path } => bg_texture(ui, path),
        _ => None,
    };
    let alt = ui.input(|i| i.modifiers.alt);
    let mut c = ed.draft.comp();
    (c.zoom, c.offset) = compose::resolve_transform(&c, src_size, out);
    ed.draft.set_comp(c);
    let reserve = if wide && ed.detail {
        220.
    } else if ed.detail {
        197.
    } else {
        137.
    };
    let canvas_h = (ui.available_height() - reserve).clamp(44., if wide { 480. } else { 138. });
    let total = ui.available_width();
    let left_w = ((total - 8.) * 0.62).max(80.);
    let right_w = (total - 8. - left_w).max(60.);
    draw_stage_labels(ui, a, ed, p, out, left_w, right_w);
    Stage {
        tex,
        src_size,
        out,
        bg_tex,
        alt,
        canvas_h,
        left_w,
        right_w,
    }
}

pub(crate) fn editor_canvases(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    p: &theme::Palette,
    stage: &Stage,
) {
    let Stage {
        tex,
        src_size,
        out,
        bg_tex,
        alt,
        canvas_h,
        left_w,
        right_w,
        ..
    } = stage;
    let _ = a;
    ui.horizontal(|ui| {
        let (lrect, lresp) =
            ui.allocate_exact_size(vec2(*left_w, *canvas_h), Sense::click_and_drag());
        handle(
            ui, ed, lrect, &lresp, true, tex, *src_size, *out, *alt, bg_tex, p,
        );
        let (rrect, rresp) =
            ui.allocate_exact_size(vec2(*right_w, *canvas_h), Sense::click_and_drag());
        handle(
            ui, ed, rrect, &rresp, false, tex, *src_size, *out, *alt, bg_tex, p,
        );
    });
}

fn draw_stage_labels(
    ui: &mut Ui,
    a: &Ctx,
    ed: &EditorState,
    p: &theme::Palette,
    _out: (u32, u32),
    left_w: f32,
    right_w: f32,
) {
    let total = ui.available_width();
    let (labels, _) = ui.allocate_exact_size(vec2(total, 17.), Sense::hover());
    let c = ed.draft.comp();
    let caption = if a.export.source.is_none() {
        a.prefs.lang.text().sample
    } else {
        a.prefs.lang.text().position
    };
    for (x, width, label, sub) in [
        (
            labels.left(),
            left_w,
            caption,
            format!("X {:.0}%  Y {:.0}%", c.offset[0] * 100., c.offset[1] * 100.),
        ),
        (
            labels.left() + left_w + 6.,
            right_w,
            a.prefs.lang.text().result,
            match crate::core::export::frame::output_size(
                &ed.draft,
                a.bar_source()
                    .map(|r| (r.w.max(1) as u32, r.h.max(1) as u32)),
            )
            .known()
            {
                Some((w, h)) => format!("{w}×{h}"),
                None => a.prefs.lang.text().source_frame.to_owned(),
            },
        ),
    ] {
        ui.painter().text(
            pos2(x, labels.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::strong(12.),
            p.text,
        );
        ui.painter().text(
            pos2(x + width, labels.center().y),
            Align2::RIGHT_CENTER,
            sub,
            FontId::proportional(11.),
            p.muted,
        );
    }
}

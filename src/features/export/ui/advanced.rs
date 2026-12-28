use super::*;

pub(crate) fn advanced(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    clamp_editing(a);
    let mut cmd = None;
    title_tabs(ui, a, &p);
    ui.add_space(2.);
    if let Some(i) = chips(ui, a, a.export.editing) {
        a.export.editing = i;
    }
    ui.spacing_mut().item_spacing.y = 3.;
    let groups = [
        (AdvGroup::Encode, a.prefs.lang.text().encode),
        (AdvGroup::Audio, a.prefs.lang.text().audio_2),
        (AdvGroup::File, a.prefs.lang.text().file),
    ];
    ui.horizontal_wrapped(|ui| {
        for (group, label) in groups {
            if ui.selectable_label(a.export.adv == group, label).clicked() {
                a.export.adv = group;
            }
        }
        if ui
            .selectable_label(false, a.prefs.lang.text().frame)
            .clicked()
        {
            let i = a.export.editing;
            open_editor(a, i);
        }
    });
    ui.separator();
    ScrollArea::vertical()
        .id_salt("export-adv")
        .max_height((ui.available_height() - 45.).max(80.))
        .show(ui, |ui| match a.export.adv {
            AdvGroup::Encode => encode_fields(ui, a, &p, a.export.editing),
            AdvGroup::Audio => audio_fields(ui, a, &p, a.export.editing),
            AdvGroup::File => cmd = file_fields(ui, a, &p, a.export.editing).or(cmd.take()),
        });
    issues(ui, a, &p);
    footer(ui, a, &p, cmd)
}

pub(crate) fn row_label(ui: &mut Ui, p: &theme::Palette, text: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(123., 24.), Sense::hover());
    ui.painter().text(
        r.left_center(),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.),
        p.muted,
    );
}

pub(crate) fn encode_fields(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    encode_format_row(ui, a, p, index);
    encode_fps_row(ui, a, p, index);
    encode_rate_mode(ui, a, p, index);
    encode_rate_value(ui, a, p, index);
    encode_key_row(ui, a, p, index);
    encode_encoder_row(ui, a, p, index);
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

pub(crate) fn encode_rate_mode(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().quality);
        let mut rate = a.prefs.export.draft.outputs[index].encode.rate;
        for (r, name) in [
            (RateControl::Vbr, "VBR"),
            (RateControl::Cbr, "CBR"),
            (RateControl::Crf(20), "CRF"),
        ] {
            if ui.selectable_label(rate.label() == name, name).clicked() {
                rate = match r {
                    RateControl::Crf(_) => RateControl::Crf(
                        if a.prefs.export.draft.outputs[index].encode.codec == Codec::Vp9 {
                            32
                        } else {
                            20
                        },
                    ),
                    other => other,
                };
            }
        }
        let out = &mut a.prefs.export.draft.outputs[index];
        if out.encode.rate != rate {
            out.encode.rate = rate;
            out.mark_custom();
        }
    });
}

pub(crate) fn encode_rate_value(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    match a.prefs.export.draft.outputs[index].encode.rate {
        RateControl::Crf(default) => {
            let mut q = a.prefs.export.draft.outputs[index]
                .encode
                .rate
                .crf()
                .unwrap_or(default);
            let max = if a.prefs.export.draft.outputs[index].encode.codec == Codec::Vp9 {
                63
            } else {
                51
            };
            ui.horizontal(|ui| {
                row_label(ui, p, "CRF");
                if ui
                    .add(theme::slider(Slider::new(&mut q, 0..=max)))
                    .changed()
                {
                    let out = &mut a.prefs.export.draft.outputs[index];
                    out.encode.rate = RateControl::Crf(q);
                    out.mark_custom();
                }
            });
        }
        _ => {
            ui.horizontal(|ui| {
                row_label(ui, p, a.prefs.lang.text().bitrate);
                let mut kbps = a.prefs.export.draft.outputs[index].encode.video_kbps;
                if ui
                    .add(DragValue::new(&mut kbps).range(100..=200_000).speed(100.))
                    .changed()
                {
                    let out = &mut a.prefs.export.draft.outputs[index];
                    out.encode.video_kbps = kbps;
                    out.mark_custom();
                }
                ui.label("kb/s");
            });
        }
    }
}

pub(crate) fn encode_key_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().keyframes);
        let mut gop = a.prefs.export.draft.outputs[index].encode.gop;
        if ui.add(DragValue::new(&mut gop).range(0..=1200)).changed() {
            let out = &mut a.prefs.export.draft.outputs[index];
            out.encode.gop = gop;
            out.mark_custom();
        }
        ui.label(
            RichText::new(if gop == 0 {
                a.prefs.lang.text().auto_2s
            } else {
                a.prefs.lang.text().frames
            })
            .size(11.)
            .color(p.muted),
        );
    });
}

pub(crate) fn encode_encoder_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().encoder);
        let mut encoder = a.prefs.export.draft.outputs[index].encode.encoder;
        combo("adv-encoder")
            .selected_text(encoder.label(vi(a)))
            .width(150.)
            .show_ui(ui, |ui| {
                for e in [Encoder::Auto, Encoder::Cpu, Encoder::Gpu] {
                    ui.selectable_value(&mut encoder, e, e.label(vi(a)));
                }
            });
        let out = &mut a.prefs.export.draft.outputs[index];
        if out.encode.encoder != encoder {
            out.encode.encoder = encoder;
            out.mark_custom();
        }
    });
}

fn encode_format_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().format);
        let mut container = a.prefs.export.draft.outputs[index].encode.container;
        combo("adv-container")
            .selected_text(container.label())
            .width(110.)
            .show_ui(ui, |ui| {
                for c in Container::all() {
                    ui.selectable_value(&mut container, c, c.label());
                }
            });
        if container != a.prefs.export.draft.outputs[index].encode.container {
            let out = &mut a.prefs.export.draft.outputs[index];
            out.encode.container = container;
            out.encode.codec = container.codec();
            if out.comp().background.is_transparent()
                && !compose::alpha_supported(container, out.encode.codec)
            {
                out.mark_custom();
            }
            a.export.issues = validate::validate(&a.prefs.export.draft);
        }
        ui.label(
            RichText::new(a.prefs.export.draft.outputs[index].encode.codec.name())
                .size(12.)
                .color(p.muted),
        );
    });
}

fn encode_fps_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().frame_rate);
        let mut fps = a.prefs.export.draft.outputs[index].fps.max(1);
        ui.add(DragValue::new(&mut fps).range(1..=120).speed(1.));
        let uses_source = a.prefs.export.draft.outputs[index].fps_source;
        let label = if uses_source {
            a.prefs.lang.text().follow_source
        } else {
            "FPS"
        };
        ui.label(RichText::new(label).size(12.).color(p.muted));
        let follow_label = a.prefs.lang.text().source;
        ui.checkbox(
            &mut a.prefs.export.draft.outputs[index].fps_source,
            follow_label,
        );
        if !a.prefs.export.draft.outputs[index].fps_source
            && fps != a.prefs.export.draft.outputs[index].fps
        {
            a.prefs.export.draft.outputs[index].fps = fps;
        }
    });
}

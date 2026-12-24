use super::*;

const RATIOS: [(&str, u32, u32); 5] = [
    ("16:9", 1920, 1080),
    ("9:16", 1080, 1920),
    ("1:1", 1080, 1080),
    ("4:5", 1080, 1350),
    ("21:9", 2560, 1080),
];

pub(crate) fn detail_page(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    let index = a
        .export
        .detail_index
        .min(a.prefs.export.draft.outputs.len().saturating_sub(1));
    a.export.editing = index;
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        cancel_detail(a);
        return None;
    }
    let name = a.prefs.export.draft.outputs[index].name.clone();
    let title = if a.export.detail_adding {
        format!("{} · {}", t.outputs_title, t.custom)
    } else {
        format!("{} · {}", t.edit_output, name)
    };
    let mut closed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(theme::strong(18.)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(
                    Button::new(
                        RichText::new(if a.export.detail_adding {
                            t.add_output
                        } else {
                            t.save_changes
                        })
                        .color(p.on_accent),
                    )
                    .fill(p.blue),
                )
                .clicked()
            {
                save_detail(a);
                closed = true;
            }
            if ui.button(t.cancel_2).clicked() {
                cancel_detail(a);
                closed = true;
            }
        });
    });
    if closed {
        return None;
    }
    ui.add_space(4.);
    let mut cmd = None;
    ScrollArea::vertical()
        .id_salt("export-detail")
        .max_height((ui.available_height() - 48.).max(120.))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.;
            let (preview, _) = ui.allocate_exact_size(vec2(56., 56.), Sense::hover());
            thumbnail(ui, a, index, preview);
            detail_identity(ui, a, &p, index);
            ui.separator();
            detail_video(ui, a, &p, index);
            ui.separator();
            detail_encode(ui, a, &p, index);
            ui.separator();
            audio_fields(ui, a, &p, index);
            ui.separator();
            cmd = file_fields(ui, a, &p, index).or(cmd.take());
            ui.separator();
            if ui.button(t.frame).clicked() {
                open_editor(a, index);
            }
        });
    cmd
}

fn detail_identity(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    let t = a.prefs.lang.text();
    ui.horizontal(|ui| {
        row_label(ui, p, t.display_name);
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].name).desired_width(220.),
        );
    });
    let current = a.prefs.export.draft.outputs[index].preset.clone();
    let mut picked: Option<String> = None;
    let selected = platform_names(vi(a))
        .into_iter()
        .find(|(k, _)| current.starts_with(*k))
        .map_or(t.custom, |(_, name)| name);
    ui.horizontal(|ui| {
        row_label(ui, p, t.platform);
        combo("detail-platform")
            .selected_text(selected)
            .width(150.)
            .show_ui(ui, |ui| {
                for (k, name) in platform_names(vi(a)) {
                    if ui.selectable_label(current.starts_with(k), name).clicked() {
                        picked = Some(k.to_owned());
                    }
                }
                if ui.selectable_label(current == "custom", t.custom).clicked() {
                    picked = Some("custom".into());
                }
            });
    });
    if let Some(key) = picked {
        apply_detail_platform(a, index, &key);
    }
    let mut container = a.prefs.export.draft.outputs[index].encode.container;
    ui.horizontal(|ui| {
        row_label(ui, p, t.format_codec);
        combo("detail-container")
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

fn detail_video(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    let t = a.prefs.lang.text();
    let current_ratio = a.prefs.export.draft.outputs[index].ratio.clone();
    let mut picked_ratio: Option<String> = None;
    ui.horizontal(|ui| {
        row_label(ui, p, t.frame_ratio);
        for (key, _, _) in RATIOS {
            if ui.selectable_label(current_ratio == key, key).clicked() {
                picked_ratio = Some((*key).to_owned());
            }
        }
        if ui
            .selectable_label(current_ratio == "custom", t.custom)
            .clicked()
        {
            picked_ratio = Some("custom".into());
        }
    });
    if let Some(key) = picked_ratio {
        apply_detail_ratio(a, index, &key);
    }
    ui.horizontal(|ui| {
        row_label(ui, p, t.size_fps);
        let out = &mut a.prefs.export.draft.outputs[index];
        let mut w = out.width.max(2);
        let mut h = out.height.max(2);
        let mut fps = out.fps.max(1);
        if ui
            .add(DragValue::new(&mut w).range(16..=7680).speed(2.))
            .changed()
        {
            out.width = w;
            out.follow_source = false;
            out.ratio = "custom".into();
        }
        ui.label("×");
        if ui
            .add(DragValue::new(&mut h).range(16..=7680).speed(2.))
            .changed()
        {
            out.height = h;
            out.follow_source = false;
            out.ratio = "custom".into();
        }
        ui.add_space(6.);
        if ui
            .add(DragValue::new(&mut fps).range(1..=120).speed(1.))
            .changed()
        {
            out.fps = fps;
            out.fps_source = false;
        }
        ui.label("FPS");
        ui.checkbox(&mut out.fps_source, t.source);
    });
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

fn detail_encode(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    let t = a.prefs.lang.text();
    let current = a.prefs.export.draft.outputs[index].quality;
    let mut picked = current;
    ui.horizontal(|ui| {
        row_label(ui, p, t.quality);
        for q in Quality::all() {
            if ui.selectable_label(current == q, q.label(vi(a))).clicked() {
                picked = q;
            }
        }
        if ui
            .selectable_label(current == Quality::Custom, Quality::Custom.label(vi(a)))
            .clicked()
        {
            picked = Quality::Custom;
        }
    });
    if picked != current {
        apply_quality(a, index, picked);
    }
    if matches!(
        a.prefs.export.draft.outputs[index].quality,
        Quality::Custom | Quality::VeryHigh
    ) {
        let out = &a.prefs.export.draft.outputs[index];
        let rate = out.encode.rate.label();
        let value = if let Some(crf) = out.encode.rate.crf() {
            format!("{crf} CRF")
        } else {
            format!("{} kb/s", out.encode.video_kbps)
        };
        let gop = if out.encode.gop == 0 {
            t.auto_2s.to_owned()
        } else {
            format!("{} {}", out.encode.gop, t.frames)
        };
        ui.horizontal(|ui| {
            ui.add_space(123.);
            ui.label(
                RichText::new(format!("{rate} · {value} · {gop}"))
                    .size(11.)
                    .color(p.muted),
            );
        });
    }
    encode_encoder_row(ui, a, p, index);
    encode_rate_mode(ui, a, p, index);
    encode_rate_value(ui, a, p, index);
    encode_key_row(ui, a, p, index);
}

fn apply_detail_platform(a: &mut Ctx, index: usize, key: &str) {
    let (id, suffix, level) = {
        let out = &a.prefs.export.draft.outputs[index];
        (out.id.clone(), out.file.suffix.clone(), out.level.clone())
    };
    let preset = if key == "custom" {
        None
    } else {
        catalog::preset_id(key, &level).or_else(|| catalog::preset_id(key, "high"))
    };
    if let Some(preset) = preset {
        if let Some(draft) = catalog::draft_from_preset(preset, &id, &suffix, vi(a)) {
            let out = &mut a.prefs.export.draft.outputs[index];
            out.preset = draft.preset;
            out.level = draft.level;
            out.quality = draft.quality;
            out.width = draft.width;
            out.height = draft.height;
            out.ratio = draft.ratio;
            out.follow_source = draft.follow_source;
            out.fps = draft.fps;
            out.fps_source = draft.fps_source;
            out.encode = draft.encode;
            out.audio = draft.audio;
        }
    } else {
        let out = &mut a.prefs.export.draft.outputs[index];
        out.preset = "custom".into();
        out.level = "custom".into();
        out.quality = Quality::Custom;
    }
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

fn apply_detail_ratio(a: &mut Ctx, index: usize, key: &str) {
    let out = &mut a.prefs.export.draft.outputs[index];
    out.follow_source = false;
    if let Some((_, w, h)) = RATIOS.iter().find(|(k, _, _)| *k == key) {
        out.ratio = (*key).into();
        out.width = *w;
        out.height = *h;
    } else {
        out.ratio = "custom".into();
    }
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

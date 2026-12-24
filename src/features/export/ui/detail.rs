use super::*;

const RATIOS: [(&str, u32, u32); 6] = [
    ("16:9", 1920, 1080),
    ("9:16", 1080, 1920),
    ("1:1", 1080, 1080),
    ("4:3", 1440, 1080),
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
            detail_encode_advanced(ui, a, &p, index);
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
    let out = &a.prefs.export.draft.outputs[index];
    let current_ratio = out.ratio.clone();
    let follow_source = out.follow_source;
    let mut picked_ratio: Option<String> = None;
    ui.horizontal(|ui| {
        row_label(ui, p, t.ratio);
        if ui
            .selectable_label(current_ratio == "source" && follow_source, t.source)
            .clicked()
        {
            picked_ratio = Some("source".into());
        }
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
        row_label(ui, p, t.resolution);
        let mut picked: Option<Option<(u32, u32)>> = None;
        let label = if a.prefs.export.draft.outputs[index].follow_source {
            t.source.to_owned()
        } else {
            let o = &a.prefs.export.draft.outputs[index];
            format!("{}×{}", o.width, o.height)
        };
        combo("detail-resolution")
            .selected_text(label)
            .width(150.)
            .show_ui(ui, |ui| {
                let o = &a.prefs.export.draft.outputs[index];
                if ui.selectable_label(o.follow_source, t.source).clicked() {
                    picked = Some(None);
                }
                for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
                    if ui
                        .selectable_label(
                            !o.follow_source && o.width == w && o.height == h,
                            format!("{w}×{h}"),
                        )
                        .clicked()
                    {
                        picked = Some(Some((w, h)));
                    }
                }
            });
        if let Some(size) = picked {
            let out = &mut a.prefs.export.draft.outputs[index];
            match size {
                None => {
                    out.follow_source = true;
                    out.ratio = "source".into();
                }
                Some((w, h)) => {
                    out.follow_source = false;
                    out.width = w;
                    out.height = h;
                    out.ratio = crate::core::export::catalog::ratio_label(w, h);
                }
            }
        }
    });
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
            .add(DragValue::new(&mut fps).range(1..=240).speed(1.))
            .changed()
        {
            out.fps = fps;
            out.fps_source = false;
        }
        ui.label("FPS");
        ui.checkbox(&mut out.fps_source, t.source);
    });
    ui.horizontal(|ui| {
        row_label(ui, p, t.scale_filter);
        let mut picked = a.prefs.export.draft.outputs[index].comp().scale;
        combo("detail-scale")
            .selected_text(picked.label(vi(a)))
            .width(170.)
            .show_ui(ui, |ui| {
                for f in ScaleFilter::all() {
                    ui.selectable_value(&mut picked, f, f.label(vi(a)));
                }
            });
        if picked != a.prefs.export.draft.outputs[index].comp().scale {
            let mut comp = a.prefs.export.draft.outputs[index].comp();
            comp.scale = picked;
            a.prefs.export.draft.outputs[index].set_comp(comp);
        }
    });
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

fn detail_encode(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    let t = a.prefs.lang.text();
    let current = a.prefs.export.draft.outputs[index].quality;
    let mut picked = current;
    ui.horizontal(|ui| {
        row_label(ui, p, t.quality);
        for q in Quality::all_quick() {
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

fn detail_encode_advanced(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) {
    let t = a.prefs.lang.text();
    let out = &a.prefs.export.draft.outputs[index];
    let codec = out.encode.codec;
    let encoder = out.encode.encoder;
    let current_preset = out.encode.preset;
    let cpu_used = out.encode.cpu_used;
    ui.horizontal(|ui| {
        row_label(ui, p, t.speed_preset);
        let options: Vec<SpeedPreset> = if codec == Codec::Vp9 {
            SpeedPreset::vp9_presets().to_vec()
        } else if encoder == Encoder::Gpu {
            SpeedPreset::nvenc_presets().to_vec()
        } else {
            SpeedPreset::cpu_presets().to_vec()
        };
        let mut picked = None;
        combo("detail-preset")
            .selected_text(current_preset.label(vi(a)))
            .width(150.)
            .show_ui(ui, |ui| {
                for s in options {
                    if ui
                        .selectable_label(current_preset == s, s.label(vi(a)))
                        .clicked()
                    {
                        picked = Some(s);
                    }
                }
            });
        if let Some(s) = picked {
            a.prefs.export.draft.outputs[index].encode.preset = s;
            a.prefs.export.draft.outputs[index].mark_custom();
        }
        if codec == Codec::Vp9 {
            ui.label("cpu-used");
            let mut used = cpu_used;
            if ui
                .add(DragValue::new(&mut used).range(0..=8).speed(1.))
                .changed()
            {
                a.prefs.export.draft.outputs[index].encode.cpu_used = used;
            }
        }
    });
    if codec == Codec::H264 {
        let mut picked_tune = a.prefs.export.draft.outputs[index].encode.tune;
        ui.horizontal(|ui| {
            row_label(ui, p, t.tune);
            combo("detail-tune")
                .selected_text(picked_tune.label(vi(a)))
                .width(150.)
                .show_ui(ui, |ui| {
                    for tune in Tune::all() {
                        ui.selectable_value(&mut picked_tune, tune, tune.label(vi(a)));
                    }
                });
        });
        if picked_tune != a.prefs.export.draft.outputs[index].encode.tune {
            a.prefs.export.draft.outputs[index].encode.tune = picked_tune;
            a.prefs.export.draft.outputs[index].mark_custom();
        }
    }
    let mut picked_px = a.prefs.export.draft.outputs[index].encode.pixel_format;
    ui.horizontal(|ui| {
        row_label(ui, p, t.pixel_format);
        combo("detail-pixel")
            .selected_text(picked_px.label(vi(a)))
            .width(170.)
            .show_ui(ui, |ui| {
                for px in PixelFormat::all() {
                    ui.selectable_value(&mut picked_px, px, px.label(vi(a)));
                }
            });
    });
    if picked_px != a.prefs.export.draft.outputs[index].encode.pixel_format {
        a.prefs.export.draft.outputs[index].encode.pixel_format = picked_px;
        a.prefs.export.draft.outputs[index].mark_custom();
    }
    let mut picked_profile = a.prefs.export.draft.outputs[index].encode.profile;
    ui.horizontal(|ui| {
        row_label(ui, p, t.profile);
        combo("detail-profile")
            .selected_text(picked_profile.label(vi(a)))
            .width(150.)
            .show_ui(ui, |ui| {
                for prof in if codec == Codec::Vp9 {
                    Profile::vp9().to_vec()
                } else {
                    Profile::h264().to_vec()
                } {
                    ui.selectable_value(&mut picked_profile, prof, prof.label(vi(a)));
                }
            });
    });
    if picked_profile != a.prefs.export.draft.outputs[index].encode.profile {
        a.prefs.export.draft.outputs[index].encode.profile = picked_profile;
        a.prefs.export.draft.outputs[index].mark_custom();
    }
    let mut lossless = a.prefs.export.draft.outputs[index].encode.lossless;
    ui.horizontal(|ui| {
        row_label(ui, p, t.lossless);
        if ui.checkbox(&mut lossless, "").changed() {
            let out = &mut a.prefs.export.draft.outputs[index];
            out.encode.lossless = lossless;
            if lossless {
                out.encode.rate = RateControl::Crf(0);
                out.encode.encoder = Encoder::Cpu;
            }
            out.mark_custom();
        }
    });
    ui.separator();
    if ui.button(t.max_quality).clicked() {
        apply_max_quality(a, index);
    }
    ui.label(RichText::new(t.max_quality_hint).size(11.).color(p.muted));
    if a.prefs.export.draft.outputs[index].encode.lossless
        || matches!(
            a.prefs.export.draft.outputs[index].encode.preset,
            SpeedPreset::Slow | SpeedPreset::Slower | SpeedPreset::Veryslow
        )
    {
        ui.label(
            RichText::new(t.intermediate_warning)
                .size(11.)
                .color(p.warning),
        );
    }
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

fn apply_max_quality(a: &mut Ctx, index: usize) {
    let out = &mut a.prefs.export.draft.outputs[index];
    out.follow_source = true;
    out.ratio = "source".into();
    out.encode.rate = RateControl::Crf(12);
    out.encode.lossless = false;
    out.encode.preset = SpeedPreset::Slow;
    out.encode.pixel_format = PixelFormat::Yuv444p;
    out.encode.encoder = Encoder::Cpu;
    out.encode.tune = Tune::None;
    let mut comp = out.comp();
    comp.scale = ScaleFilter::Lanczos;
    out.set_comp(comp);
    out.mark_custom();
    a.prefs.video.intermediate = Intermediate::Lossless;
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

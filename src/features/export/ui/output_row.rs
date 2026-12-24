use super::*;

pub(crate) fn output_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) -> bool {
    let name = a.prefs.export.draft.outputs[index].name.clone();
    let out = &a.prefs.export.draft.outputs[index];
    let format = out.encode.container.label();
    let ratio = crate::i18n::labels::ratio_text(out, crate::i18n::Language::from_vi(vi(a)));
    let spec = match output_frame(a, index).known() {
        Some((w, h)) => format!("{w} × {h} · {ratio} · {format}"),
        None => format!("{} · {ratio} · {format}", a.prefs.lang.text().source_frame),
    };
    let mut remove = false;
    ui.horizontal(|ui| {
        output_row_leading(ui, a, p, index, &name, &spec);
        remove = output_row_trailing(ui, a, p, index, &name);
    });
    ui.painter().hline(
        ui.max_rect().x_range(),
        ui.cursor().top(),
        Stroke::new(1_f32, p.edge),
    );
    remove
}

fn output_row_leading(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    index: usize,
    name: &str,
    spec: &str,
) {
    let (logo, _) = ui.allocate_exact_size(vec2(30., 46.), Sense::hover());
    let tile = Rect::from_center_size(logo.center(), vec2(27., 27.));
    brand(ui, p, tile, name);
    let dest_w = (ui.available_width() - 196. - 5. * ui.spacing().item_spacing.x).max(70.);
    let (dest, resp) = ui.allocate_exact_size(vec2(dest_w, 46.), Sense::click());
    ui.painter().with_clip_rect(dest).text(
        pos2(dest.left(), dest.center().y - 9.),
        Align2::LEFT_CENTER,
        if name.trim().is_empty() {
            a.prefs.lang.text().output
        } else {
            name
        },
        theme::strong(14.),
        p.text,
    );
    ui.painter().with_clip_rect(dest).text(
        pos2(dest.left(), dest.center().y + 10.),
        Align2::LEFT_CENTER,
        spec,
        FontId::proportional(12.),
        p.muted,
    );
    if resp.clicked() {
        a.export.editing = index;
        a.export.view = ExportView::Pick;
    }
}

fn output_row_trailing(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    index: usize,
    name: &str,
) -> bool {
    let (thumb, tresp) = ui.allocate_exact_size(vec2(52., 46.), Sense::click());
    let inner = Rect::from_center_size(thumb.center(), vec2(46., 40.));
    thumbnail(ui, a, index, inner);
    if tresp.clicked() {
        open_editor(a, index);
    }
    tresp.on_hover_text(a.prefs.lang.text().edit_frame);
    quality_combo(ui, a, index);
    let (chev, chresp) = ui.allocate_exact_size(vec2(22., 46.), Sense::click());
    Icon::ChevronRight.paint_motion(
        ui,
        chresp.id,
        chev.center(),
        if chresp.hovered() { p.blue } else { p.muted },
        15.,
        chresp.hovered(),
        chresp.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    if chresp.clicked() {
        open_advanced(a, index);
    }
    let allowed = a.prefs.export.draft.outputs.len() > 1;
    let (rect, resp) = ui.allocate_exact_size(
        vec2(26., 30.),
        if allowed {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if allowed && resp.hovered() {
        ui.painter().rect_filled(rect, 6, p.tab_active);
    }
    Icon::Close.paint_motion(
        ui,
        resp.id,
        rect.center(),
        if !allowed {
            p.edge
        } else if resp.hovered() {
            p.danger
        } else {
            p.muted
        },
        17.,
        allowed && resp.hovered(),
        allowed && resp.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    let remove = allowed && resp.clicked();
    resp.on_hover_text(if allowed {
        format!("{} {name}", a.prefs.lang.text().remove_output)
    } else {
        a.prefs.lang.text().keep_at_least_one_output.to_owned()
    });
    remove
}

pub(crate) fn quality_combo(ui: &mut Ui, a: &mut Ctx, index: usize) {
    let current = a.prefs.export.draft.outputs[index].quality;
    let mut picked = current;
    combo(("export-quality", index))
        .selected_text(current.label(vi(a)))
        .width(96.)
        .show_ui(ui, |ui| {
            for level in Quality::all() {
                ui.selectable_value(&mut picked, level, level.label(vi(a)));
            }
            ui.selectable_value(&mut picked, Quality::Custom, Quality::Custom.label(vi(a)));
        });
    if picked != current {
        apply_quality(a, index, picked);
    }
}

pub(crate) fn apply_quality(a: &mut Ctx, index: usize, q: Quality) {
    let source = source_dims(a);
    let fps = a.source_fps();
    a.prefs
        .export
        .draft
        .set_quality(Some(index), q, source, fps);
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

pub(crate) fn estimate_text(a: &Ctx) -> String {
    let source = source_dims(a);
    let mut total: u32 = 0;
    let mut pending = false;
    for o in a.prefs.export.draft.enabled() {
        let size = output_frame(
            a,
            a.prefs
                .export
                .draft
                .outputs
                .iter()
                .position(|x| x.id == o.id)
                .unwrap_or(0),
        )
        .known();
        let fps = if o.fps_source {
            a.source_fps()
        } else {
            o.fps.max(1)
        };
        let video = if o.quality != Quality::Custom {
            match size {
                Some((w, h)) => o.quality.kbps(w, h, fps),
                None => {
                    pending = true;
                    0
                }
            }
        } else {
            if o.follow_source && size.is_none() {
                pending = true;
            }
            o.encode.video_kbps
        };
        let audio = if o.audio.mode == AudioMode::Off {
            0
        } else {
            o.audio.kbps
        };
        total = total.saturating_add(video + audio);
    }
    let files = a.prefs.export.draft.enabled_count();
    if pending || (source.is_none() && a.prefs.export.draft.enabled().any(|o| o.follow_source)) {
        return format!(
            "{} {} · {}",
            files,
            a.prefs.lang.text().files,
            a.prefs.lang.text().source_frame
        );
    }
    format!(
        "{} {} · ≈ {:.0} MB/{}",
        files,
        a.prefs.lang.text().files,
        crate::core::export::resolve::estimate_mb_per_min(total),
        a.prefs.lang.text().min
    )
}

pub(crate) fn footer(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    cmd: Option<Action>,
) -> Option<Action> {
    let mut cmd = cmd;
    ui.add_space((ui.available_height() - 41.).max(0.));
    ui.separator();
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 176.).max(60.);
        ui.allocate_ui_with_layout(
            vec2(width, 22.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(RichText::new(estimate_text(a)).size(12.).color(p.muted));
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let blocked = a.export.issues.iter().filter(|i| i.is_error()).count() > 0;
            if ui
                .add_enabled(
                    !blocked,
                    Button::new(RichText::new(a.prefs.lang.text().apply).color(p.on_accent))
                        .fill(p.blue),
                )
                .clicked()
            {
                cmd = Some(Action::ExportApply);
            }
            if ui.button(a.prefs.lang.text().cancel_2).clicked() {
                cmd = Some(Action::ExportCancel);
            }
        });
    });
    cmd
}

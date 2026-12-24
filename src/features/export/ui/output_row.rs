use super::*;

pub(crate) fn output_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) -> bool {
    let name = a.prefs.export.draft.outputs[index].name.clone();
    let mut remove = false;
    Frame::new()
        .fill(p.well)
        .corner_radius(10.)
        .inner_margin(Margin {
            left: 12,
            right: 12,
            top: 10,
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (logo, _) = ui.allocate_exact_size(vec2(28., 28.), Sense::hover());
                brand(
                    ui,
                    p,
                    Rect::from_center_size(logo.center(), vec2(26., 26.)),
                    &name,
                );
                ui.add_space(6.);
                ui.label(
                    RichText::new(if name.trim().is_empty() {
                        a.prefs.lang.text().output
                    } else {
                        &name
                    })
                    .font(theme::strong(14.)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let allowed = a.prefs.export.draft.outputs.len() > 1;
                    remove = output_row_actions(ui, a, p, index, &name, allowed);
                });
            });
            ui.add_space(6.);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(a.prefs.lang.text().quality)
                        .size(12.)
                        .color(p.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    output_quality_chips(ui, a, index);
                });
            });
            ui.add_space(4.);
            ui.label(
                RichText::new(output_summary(a, index))
                    .size(12.)
                    .color(p.muted),
            );
        });
    ui.add_space(8.);
    remove
}

fn output_row_actions(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    index: usize,
    name: &str,
    allowed: bool,
) -> bool {
    let (trash_rect, trash_resp) = ui.allocate_exact_size(
        vec2(26., 26.),
        if allowed {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if allowed && trash_resp.hovered() {
        ui.painter().rect_filled(trash_rect, 6, p.tab_active);
    }
    Icon::Trash.paint_motion(
        ui,
        trash_resp.id,
        trash_rect.center(),
        if !allowed {
            p.edge
        } else if trash_resp.hovered() {
            p.danger
        } else {
            p.muted
        },
        15.,
        allowed && trash_resp.hovered(),
        allowed && trash_resp.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    let trash_clicked = allowed && trash_resp.clicked();
    trash_resp.on_hover_text(if allowed {
        format!("{} {name}", a.prefs.lang.text().remove_output)
    } else {
        a.prefs.lang.text().keep_at_least_one_output.to_owned()
    });
    let (edit_rect, edit_resp) = ui.allocate_exact_size(vec2(26., 26.), Sense::click());
    if edit_resp.hovered() {
        ui.painter().rect_filled(edit_rect, 6, p.tab_active);
    }
    Icon::Pencil.paint_motion(
        ui,
        edit_resp.id,
        edit_rect.center(),
        if edit_resp.hovered() { p.blue } else { p.muted },
        15.,
        edit_resp.hovered(),
        edit_resp.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    let edit_clicked = edit_resp.clicked();
    edit_resp.on_hover_text(a.prefs.lang.text().edit_output);
    if edit_clicked {
        open_detail(a, index, false);
    }
    trash_clicked
}

fn output_quality_chips(ui: &mut Ui, a: &mut Ctx, index: usize) {
    let current = a.prefs.export.draft.outputs[index].quality;
    let mut picked = current;
    for q in [Quality::Saving, Quality::Standard, Quality::High] {
        if ui.selectable_label(current == q, q.label(vi(a))).clicked() {
            picked = q;
        }
    }
    if !matches!(current, Quality::High | Quality::Standard | Quality::Saving) {
        ui.label(RichText::new(current.label(vi(a))).size(12.));
    }
    if picked != current {
        apply_quality(a, index, picked);
    }
}

pub(crate) fn output_summary(a: &Ctx, index: usize) -> String {
    let out = &a.prefs.export.draft.outputs[index];
    let dims = match output_frame(a, index).known() {
        Some((w, h)) => format!("{w}×{h}"),
        None => a.prefs.lang.text().source_frame.to_owned(),
    };
    let fps = if out.fps_source {
        a.source_fps()
    } else {
        out.fps.max(1)
    };
    let mut text = format!(
        "1 {} · {} · {} · {} FPS",
        a.prefs.lang.text().files,
        out.encode.container.label(),
        dims,
        fps
    );
    if out.audio.mode == AudioMode::Off {
        text.push_str(" · ");
        text.push_str(a.prefs.lang.text().no_audio_short);
    }
    text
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

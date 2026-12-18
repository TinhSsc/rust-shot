use super::*;

pub(crate) fn output_row(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, index: usize) -> bool {
    let name = a.prefs.export.draft.outputs[index].name.clone();
    let dims = output_size(a, index);
    let spec = format!("{} × {}", dims.0, dims.1);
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
            tr(a, "Đầu ra", "Output")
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
    tresp.on_hover_text(tr(a, "Chỉnh khung hình", "Edit frame"));
    quality_combo(ui, a, index);
    let (chev, chresp) = ui.allocate_exact_size(vec2(22., 46.), Sense::click());
    Icon::ChevronRight.paint(
        ui,
        chev.center(),
        if chresp.hovered() { p.blue } else { p.muted },
        15.,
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
    Icon::Close.paint(
        ui,
        rect.center(),
        if !allowed {
            p.edge
        } else if resp.hovered() {
            p.danger
        } else {
            p.muted
        },
        17.,
    );
    let remove = allowed && resp.clicked();
    resp.on_hover_text(if allowed {
        format!("{} {name}", tr(a, "Bỏ đầu ra", "Remove output"))
    } else {
        tr(a, "Cần giữ ít nhất một đầu ra", "Keep at least one output").to_owned()
    });
    remove
}

pub(crate) fn quality_combo(ui: &mut Ui, a: &mut Ctx, index: usize) {
    let current = a.prefs.export.draft.outputs[index].quality;
    let mut picked = current;
    ComboBox::from_id_salt(("export-quality", index))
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
    let (w, h, fps) = output_size(a, index);
    let out = &mut a.prefs.export.draft.outputs[index];
    out.quality = q;
    out.level = q.level().into();
    if q != Quality::Custom {
        out.encode.video_kbps = q.kbps(w, h, fps);
        out.encode.rate = RateControl::Vbr;
    }
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

pub(crate) fn estimate_text(a: &Ctx) -> String {
    let total: u32 = a
        .prefs
        .export
        .draft
        .enabled()
        .map(|o| {
            o.encode.video_kbps
                + if o.audio.mode == AudioMode::Off {
                    0
                } else {
                    o.audio.kbps
                }
        })
        .sum();
    let files = a.prefs.export.draft.enabled_count();
    format!(
        "{} {} · ≈ {:.0} MB/{}",
        files,
        tr(a, "tệp", "files"),
        crate::core::export::resolve::estimate_mb_per_min(total),
        tr(a, "phút", "min")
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
                    Button::new(RichText::new(tr(a, "Áp dụng", "Apply")).color(p.on_accent))
                        .fill(p.blue),
                )
                .clicked()
            {
                cmd = Some(Action::ExportApply);
            }
            if ui.button(tr(a, "Hủy", "Cancel")).clicked() {
                cmd = Some(Action::ExportCancel);
            }
        });
    });
    cmd
}

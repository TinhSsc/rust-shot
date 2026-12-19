use super::*;

pub(crate) fn pick(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let cmd = None;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr(a, "Chọn nền tảng", "Choose a platform")).font(theme::strong(18.)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(tr(a, "Quay lại", "Back")).clicked() {
                a.export.view = ExportView::Basic;
            }
        });
    });
    let index = a.export.editing;
    let adding = index == a.prefs.export.draft.outputs.len();
    ui.label(
        RichText::new(format!(
            "{} {}",
            tr(a, "Áp dụng cho tệp", "Applies to file"),
            index + 1
        ))
        .size(12.)
        .color(p.muted),
    );

    let picked = pick_grid(ui, a, &p, index);
    if let Some(key) = picked {
        select_platform(a, index, &key);
    } else if !adding && a.prefs.export.draft.outputs.len() > 1 {
        ui.separator();
        if ui
            .button(tr(a, "Bỏ đầu ra này", "Remove this output"))
            .clicked()
        {
            remove_output(a, index);
        }
    }
    cmd
}

pub(crate) fn finish_output_change(a: &mut Ctx) {
    a.prefs.export.draft.template.clear();
    a.export.issues = validate::validate(&a.prefs.export.draft);
    a.export.view = ExportView::Basic;
    clamp_editing(a);
}

pub(crate) fn remove_output(a: &mut Ctx, index: usize) {
    let outputs = &mut a.prefs.export.draft.outputs;
    if outputs.len() <= 1 || index >= outputs.len() {
        return;
    }
    outputs.remove(index);
    if index < a.export.editing {
        a.export.editing -= 1;
    }
    finish_output_change(a);
}

pub(crate) fn select_platform(a: &mut Ctx, index: usize, key: &str) {
    let outputs = &a.prefs.export.draft.outputs;
    if index > outputs.len() || index >= crate::features::export::MAX_OUTPUTS {
        return;
    }
    let (id, suffix, level) = if let Some(o) = outputs.get(index) {
        (o.id.clone(), o.file.suffix.clone(), o.level.as_str())
    } else {
        let free = (1..)
            .map(|i| format!("out{i}"))
            .find(|id| {
                outputs
                    .iter()
                    .all(|o| o.id != *id && !o.file.suffix.eq_ignore_ascii_case(id))
            })
            .unwrap();
        (free.clone(), free, "high")
    };
    let preset = catalog::preset_id(key, level)
        .or_else(|| catalog::preset_id(key, "high"))
        .unwrap_or("youtube.high");
    if let Some(mut draft) = catalog::draft_from_preset(preset, &id, &suffix, vi(a)) {
        if key == "custom" {
            draft.name = tr(a, "Tuỳ chỉnh", "Custom").to_owned();
            draft.preset = "custom".into();
        }
        let outputs = &mut a.prefs.export.draft.outputs;
        if index == outputs.len() {
            outputs.push(draft);
        } else {
            outputs[index] = draft;
        }
        a.export.editing = index;
        finish_output_change(a);
    }
}

fn pick_grid(ui: &mut Ui, a: &Ctx, p: &theme::Palette, index: usize) -> Option<String> {
    let mut picked: Option<String> = None;
    ui.horizontal_wrapped(|ui| {
        for (key, name) in platform_names(vi(a)) {
            let sel = a
                .prefs
                .export
                .draft
                .outputs
                .get(index)
                .is_some_and(|o| o.preset.starts_with(key));
            let (r, resp) = ui.allocate_exact_size(vec2(140., 40.), Sense::click());
            if sel {
                ui.painter().rect_filled(r, 8, p.tab_active);
            }
            let tile = Rect::from_center_size(pos2(r.left() + 20., r.center().y), vec2(22., 22.));
            brand(ui, p, tile, name);
            ui.painter().text(
                pos2(r.left() + 38., r.center().y),
                Align2::LEFT_CENTER,
                name,
                theme::strong(13.),
                p.text,
            );
            if resp.clicked() {
                picked = Some(key.to_owned());
            }
        }
    });
    picked
}

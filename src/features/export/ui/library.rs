use super::*;

pub(crate) fn library(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let mut cmd = None;
    library_header(ui, a, &p);
    library_builtin(ui, a, &p, &mut cmd);
    ui.add_space((ui.available_height() - 80.).max(0.));
    ui.horizontal(|ui| {
        ui.label(tr(a, "Tên mẫu", "Template name"));
        ui.add(TextEdit::singleline(&mut a.export.save_name).desired_width(150.));
        if ui.button(tr(a, "Lưu mẫu", "Save")).clicked() {
            let name = a.export.save_name.trim().to_owned();
            if !name.is_empty() {
                a.prefs.export.save_template(&name);
                a.prefs.export.draft.template = name.clone();
                a.export.confirm_template = Some(name);
                cmd = Some(Action::ExportPersist);
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        let ready = a.export.confirm_template.is_some();
        let clicked = ui
            .add_enabled(
                ready,
                Button::new(RichText::new(tr(a, "Dùng mẫu", "Use template")).color(p.on_accent))
                    .fill(p.blue),
            )
            .clicked();
        if clicked {
            if let Some(name) = a.export.confirm_template.clone() {
                apply_template(a, &name);
            }
        }
        if ui.button(tr(a, "Nhập JSON…", "Import JSON…")).clicked() {
            cmd = Some(Action::ExportImport);
        }
        if ui.button(tr(a, "Xuất JSON…", "Export JSON…")).clicked() {
            cmd = Some(Action::ExportExportJson);
        }
    });
    if let Some(e) = &a.export.import_error {
        ui.label(RichText::new(e).size(11.).color(p.danger));
    }
    cmd
}

fn library_header(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr(a, "Chọn mẫu xuất", "Choose a template")).font(theme::strong(18.)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(tr(a, "Quay lại", "Back")).clicked() {
                a.export.view = ExportView::Basic;
            }
        });
    });
    ui.label(
        RichText::new(tr(
            a,
            "Mẫu thiết lập sẵn độ phân giải và FPS; bạn chỉnh tự do sau đó.",
            "A template sets the starting resolution and FPS; you can change them after.",
        ))
        .size(12.)
        .color(p.muted),
    );
}

fn library_builtin(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, cmd: &mut Option<Action>) {
    let sets = catalog::builtin_templates_localized(vi(a));
    let mut chosen: Option<usize> = None;
    let (tex, src) = source_texture(ui, a);
    ScrollArea::vertical()
        .id_salt("export-library")
        .max_height((ui.available_height() - 82.).max(90.))
        .show(ui, |ui| {
            library_sets(ui, a, p, &sets, &tex, src, &mut chosen);
            if let Some(i) = chosen {
                a.export.confirm_template = Some(sets[i].template.clone());
            }
            library_personal(ui, a, p, cmd);
        });
}

fn library_sets(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    sets: &[crate::core::export::ExportSet],
    tex: &TextureHandle,
    src: (u32, u32),
    chosen: &mut Option<usize>,
) {
    let vi = vi(a);
    for (i, set) in sets.iter().enumerate() {
        let sel = a.export.confirm_template.as_deref() == Some(set.template.as_str());
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.), Sense::click());
        if sel || resp.hovered() {
            ui.painter().rect_filled(r, 6, p.tab_active);
        }
        let label = catalog::template_label(&set.template, vi);
        let title = Rect::from_min_max(r.min, pos2(r.right() - 126., r.bottom()));
        ui.painter().with_clip_rect(title).text(
            title.left_center() + vec2(5., 0.),
            Align2::LEFT_CENTER,
            label,
            theme::strong(13.),
            if sel { p.blue } else { p.text },
        );
        for (k, o) in set.outputs.iter().enumerate() {
            let out = if o.follow_source {
                src
            } else {
                (o.width, o.height)
            };
            let cell = Rect::from_center_size(
                pos2(r.right() - 104. + 40. * k as f32, r.center().y),
                vec2(36., 32.),
            );
            let frame = editor::canvas_rect(cell, out);
            paint_composition(
                &ui.painter().with_clip_rect(frame),
                frame,
                tex,
                src,
                out,
                &o.comp(),
                None,
                false,
            );
        }
        if resp.on_hover_text(label).clicked() {
            *chosen = Some(i);
        }
    }
}

fn library_personal(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, cmd: &mut Option<Action>) {
    ui.separator();
    ui.label(RichText::new(tr(a, "Mẫu của tôi", "My templates")).font(theme::strong(13.)));
    let names: Vec<String> = a
        .prefs
        .export
        .templates
        .iter()
        .map(|t| t.name.clone())
        .collect();
    if names.is_empty() {
        ui.label(
            RichText::new(tr(a, "Chưa có mẫu cá nhân.", "No personal templates yet."))
                .size(11.)
                .color(p.muted),
        );
    }
    for name in &names {
        ui.horizontal(|ui| {
            let sel = a.export.confirm_template.as_deref() == Some(name.as_str());
            if ui.selectable_label(sel, name.as_str()).clicked() {
                a.export.confirm_template = Some(name.clone());
            }
            if ui.small_button(tr(a, "Mặc định", "Default")).clicked() {
                a.prefs.export.default_template = name.clone();
                *cmd = Some(Action::ExportPersist);
            }
            if ui.small_button(tr(a, "Xóa", "Delete")).clicked() {
                a.prefs.export.delete_template(name.as_str());
                *cmd = Some(Action::ExportPersist);
            }
        });
    }
}

pub(crate) fn apply_template(a: &mut Ctx, name: &str) {
    let is_vi = vi(a);
    let set = catalog::template_by_name(name)
        .map(|set| catalog::localize_template(&set, is_vi))
        .or_else(|| {
            a.prefs
                .export
                .templates
                .iter()
                .find(|t| t.name == name)
                .map(|t| t.set.clone())
        });
    if let Some(set) = set {
        a.prefs.export.draft = set;
        a.prefs.export.draft.template = name.to_owned();
        a.export.editing = 0;
        a.export.issues = validate::validate(&a.prefs.export.draft);
        a.export.view = ExportView::Basic;
    }
}

pub(crate) fn platform_names(vi: bool) -> [(&'static str, &'static str); 9] {
    let custom = if vi { "Tuỳ chỉnh" } else { "Custom" };
    [
        ("youtube", "YouTube"),
        ("tiktok", "TikTok"),
        ("instagram", "Instagram"),
        ("facebook", "Facebook"),
        ("linkedin", "LinkedIn"),
        ("x", "X"),
        ("vimeo", "Vimeo"),
        ("twitch", "Twitch"),
        ("custom", custom),
    ]
}

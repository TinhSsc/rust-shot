use super::*;

pub(crate) fn check(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let mut cmd = None;
    check_header(ui, a, &p);
    if a.export.checking {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(a.prefs.lang.text().testing_encoders_and_disk);
        });
        return None;
    }
    let Some(report) = a.export.check.clone() else {
        ui.label(a.prefs.lang.text().no_check_has_run_yet);
        if ui.button(a.prefs.lang.text().check_machine).clicked() {
            cmd = Some(Action::ExportCheck);
        }
        return cmd;
    };
    check_report(ui, a, &p, &report);
    ui.separator();
    let mut deferred = a.prefs.export.draft.mode == RunMode::Deferred;
    if ui
        .checkbox(&mut deferred, a.prefs.lang.text().export_after_stop)
        .changed()
    {
        a.prefs.export.draft.mode = if deferred {
            RunMode::Deferred
        } else {
            RunMode::Simultaneous
        };
        cmd = Some(Action::ExportPersist);
    }
    ui.horizontal(|ui| {
        if ui.button(a.prefs.lang.text().run_again).clicked() {
            cmd = Some(Action::ExportCheck);
        }
        if ui.button(a.prefs.lang.text().preview).clicked() {
            cmd = Some(Action::ExportPreview);
        }
    });
    cmd
}

fn check_header(ui: &mut Ui, a: &mut Ctx, _p: &theme::Palette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(a.prefs.lang.text().machine_check).font(theme::strong(18.)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(a.prefs.lang.text().back_2).clicked() {
                a.export.view = ExportView::Basic;
            }
        });
    });
}

fn check_report(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    report: &crate::core::export::probe::CheckReport,
) {
    check_report_hardware(ui, a, p, report);
    check_report_outputs(ui, a, p, report);
    check_report_note(ui, a, p, report);
}

fn check_report_hardware(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    report: &crate::core::export::probe::CheckReport,
) {
    info_row(
        ui,
        p,
        "CPU",
        format!(
            "{} {} · {}%",
            report.threads,
            a.prefs.lang.text().threads,
            report.load_percent
        ),
    );
    info_row(
        ui,
        p,
        "GPU",
        format!(
            "NVENC {} · QSV {} · MF {} · VP9 {}",
            yes(report.encoders.nvenc),
            yes(report.encoders.qsv),
            yes(report.encoders.mf),
            yes(report.encoders.vp9)
        ),
    );
    info_row(ui, p, "RAM", format!("{:.1} GB", report.ram_gb));
    info_row(
        ui,
        p,
        a.prefs.lang.text().disk,
        format!("{:.1} GB {}", report.disk_free_gb, a.prefs.lang.text().free),
    );
}

fn check_report_outputs(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    report: &crate::core::export::probe::CheckReport,
) {
    for out in &report.outputs {
        let name = a
            .prefs
            .export
            .draft
            .outputs
            .iter()
            .find(|o| o.id == out.output_id)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| out.output_id.clone());
        let label = match out.load {
            Load::Ok => a.prefs.lang.text().ok,
            Load::Heavy => a.prefs.lang.text().heavy,
        };
        info_row(ui, p, &name, format!("~{}% · {label}", out.percent));
    }
}

fn check_report_note(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    report: &crate::core::export::probe::CheckReport,
) {
    if report.deferred_suggested {
        ui.label(
            RichText::new(
                a.prefs
                    .lang
                    .text()
                    .high_load_lower_a_resolution_or_enable_export_after_stop,
            )
            .size(12.)
            .color(p.warning),
        );
    }
}

pub(crate) fn info_row(ui: &mut Ui, p: &theme::Palette, key: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(12.).color(p.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(12.).color(p.text));
        });
    });
}
pub(crate) fn yes(v: bool) -> &'static str {
    if v {
        "OK"
    } else {
        "—"
    }
}

#[derive(Default, Clone)]
struct PreviewTextures {
    gen: u64,
    handles: std::collections::HashMap<(String, u32, u32), TextureHandle>,
}
impl PreviewTextures {
    fn get(&self, gen: u64, key: &(String, u32, u32)) -> Option<TextureHandle> {
        (self.gen == gen)
            .then(|| self.handles.get(key).cloned())
            .flatten()
    }
    fn insert(&mut self, gen: u64, key: (String, u32, u32), tex: TextureHandle) {
        if self.gen != gen {
            self.handles.clear();
            self.gen = gen;
        }
        self.handles.insert(key, tex);
    }
}

fn preview_texture(ui: &Ui, gen: u64, name: &str, image: &image::RgbaImage) -> TextureHandle {
    let id = Id::new("export-preview-textures");
    let key = (name.to_owned(), image.width(), image.height());
    if let Some(tex) = ui.data(|d| {
        d.get_temp::<PreviewTextures>(id)
            .and_then(|c| c.get(gen, &key))
    }) {
        return tex;
    }
    let tex = ui.ctx().load_texture(
        format!("preview-{name}"),
        ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        ),
        TextureOptions::LINEAR,
    );
    ui.data_mut(|d| {
        let mut c = d.get_temp::<PreviewTextures>(id).unwrap_or_default();
        c.insert(gen, key, tex.clone());
        d.insert_temp(id, c);
    });
    tex
}

pub(crate) fn preview(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let mut cmd = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(a.prefs.lang.text().preview).font(theme::strong(18.)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(a.prefs.lang.text().back_2).clicked() {
                a.export.view = ExportView::Basic;
            }
        });
    });
    if a.export.previewing || a.export.previews.is_none() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(a.prefs.lang.text().grabbing_one_frame_and_building_layouts);
        });
        return None;
    }
    let previews = a.export.previews.as_deref().unwrap_or(&[]);
    let cell = ((ui.available_width() - 16.) / previews.len().max(1) as f32).max(80.);
    ScrollArea::vertical()
        .id_salt("export-preview")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (name, image) in previews {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(name).size(12.).color(p.text));
                        let max = vec2(cell - 8., 220.);
                        let scale =
                            (max.x / image.width() as f32).min(max.y / image.height() as f32);
                        let size =
                            vec2(image.width() as f32 * scale, image.height() as f32 * scale);
                        let tex = preview_texture(ui, a.export.preview_gen, name, image);
                        ui.image((tex.id(), size));
                    });
                }
            });
        });
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(a.prefs.lang.text().grab_again).clicked() {
            cmd = Some(Action::ExportPreview);
        }
    });
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_texture_cache_reads_same_generation_and_invalidates_on_new_generation() {
        let ctx = Context::default();
        let tex = ctx.load_texture(
            "preview-test",
            ColorImage::new([2, 2], Color32::TRANSPARENT),
            TextureOptions::LINEAR,
        );
        let mut cache = PreviewTextures::default();
        let key = ("out".to_owned(), 2, 2);
        assert!(cache.get(1, &key).is_none());
        cache.insert(1, key.clone(), tex.clone());
        assert_eq!(cache.get(1, &key).map(|t| t.id()), Some(tex.id()));
        assert!(cache.get(2, &key).is_none(), "new generation invalidates");
        cache.insert(2, key.clone(), tex.clone());
        assert_eq!(cache.get(2, &key).map(|t| t.id()), Some(tex.id()));
    }
}

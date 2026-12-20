use super::*;

pub(crate) fn audio_fields(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let index = a.export.editing;
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().audio_2);
        let mut mode = a.prefs.export.draft.outputs[index].audio.mode;
        combo("adv-audio")
            .selected_text(match mode {
                AudioMode::Off => a.prefs.lang.text().off_2,
                AudioMode::IfPresent => a.prefs.lang.text().if_present,
                AudioMode::Required => a.prefs.lang.text().required,
            })
            .width(150.)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut mode, AudioMode::Off, a.prefs.lang.text().off_2);
                ui.selectable_value(
                    &mut mode,
                    AudioMode::IfPresent,
                    a.prefs.lang.text().if_present,
                );
                ui.add_enabled_ui(crate::settings::Settings::audio_available(), |ui| {
                    ui.selectable_value(
                        &mut mode,
                        AudioMode::Required,
                        a.prefs.lang.text().required_not_supported,
                    );
                });
            });
        a.prefs.export.draft.outputs[index].audio.mode = mode;
    });
    ui.add_enabled_ui(
        crate::settings::Settings::audio_available()
            && a.prefs.export.draft.outputs[index].audio.mode != AudioMode::Off,
        |ui| {
            ui.horizontal(|ui| {
                row_label(ui, p, "Bitrate");
                let mut kbps = a.prefs.export.draft.outputs[index].audio.kbps;
                if ui
                    .add(DragValue::new(&mut kbps).range(32..=512).speed(8.))
                    .changed()
                {
                    a.prefs.export.draft.outputs[index].audio.kbps = kbps;
                }
                ui.label("kb/s");
                let mono = a.prefs.lang.text().mono;
                ui.checkbox(&mut a.prefs.export.draft.outputs[index].audio.mono, mono);
            });
        },
    );
    if !crate::settings::Settings::audio_available() {
        ui.label(
            RichText::new(
                a.prefs
                    .lang
                    .text()
                    .audio_is_not_captured_yet_so_the_file_has_no_audio_track,
            )
            .size(11.)
            .color(p.warning),
        );
    }
    a.export.issues = validate::validate(&a.prefs.export.draft);
}

pub(crate) fn file_fields(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) -> Option<Action> {
    let mut cmd = None;
    let index = a.export.editing;
    let dir = a.prefs.export.draft.outputs[index]
        .file
        .dir
        .clone()
        .unwrap_or_else(|| a.prefs.directories[1].clone());
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().folder);
        ui.label(
            RichText::new(dir.display().to_string())
                .size(11.)
                .color(p.muted),
        );
        if ui.button(a.prefs.lang.text().change).clicked() {
            cmd = Some(Action::PickExportDir(index));
        }
        if ui.button(a.prefs.lang.text().default).clicked() {
            a.prefs.export.draft.outputs[index].file.dir = None;
        }
    });
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().prefix);
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].file.prefix)
                .desired_width(110.),
        );
        ui.label(a.prefs.lang.text().suffix);
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].file.suffix)
                .desired_width(110.),
        );
    });
    ui.horizontal(|ui| {
        row_label(ui, p, a.prefs.lang.text().name);
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].file.name)
                .desired_width(210.),
        );
    });
    let session = "20261214-103000-a7";
    let o = &a.prefs.export.draft.outputs[index];
    let sample = crate::core::export::resolve::file_stem(
        &o.file.name,
        &o.file.prefix,
        session,
        &o.sample_suffix(index),
        index,
        &o.name,
    );
    ui.label(
        RichText::new(format!("{sample}.{}", o.encode.container.ext()))
            .size(11.)
            .color(p.muted),
    );
    a.export.issues = validate::validate(&a.prefs.export.draft);
    cmd
}

pub(crate) fn issues(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let list: Vec<Issue> = a.export.issues.clone();
    let error = list.iter().any(|i| i.severity() == Severity::Error);
    let color = if error { p.danger } else { p.warning };
    for issue in list.iter().filter(|i| i.is_error()).take(3) {
        let text = issue.code.text(vi(a));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("!").font(theme::strong(13.)).color(color));
            ui.label(RichText::new(text).size(12.).color(color));
            if issue.code == validate::IssueCode::AlphaUnsupported {
                let index = a.export.editing;
                if ui.button(a.prefs.lang.text().use_webm_vp9).clicked() {
                    let out = &mut a.prefs.export.draft.outputs[index];
                    out.encode.container = Container::Webm;
                    out.encode.codec = Codec::Vp9;
                    a.export.issues = validate::validate(&a.prefs.export.draft);
                }
            } else if !issue.output.is_empty() && ui.small_button(a.prefs.lang.text().fix).clicked()
            {
                if let Some(i) = a
                    .prefs
                    .export
                    .draft
                    .outputs
                    .iter()
                    .position(|o| o.id == issue.output)
                {
                    open_advanced(a, i);
                }
            }
        });
    }
}

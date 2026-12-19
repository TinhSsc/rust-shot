use super::*;

pub(crate) fn audio_fields(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let index = a.export.editing;
    ui.horizontal(|ui| {
        row_label(ui, p, tr(a, "Âm thanh", "Audio"));
        let mut mode = a.prefs.export.draft.outputs[index].audio.mode;
        ComboBox::from_id_salt("adv-audio")
            .selected_text(match mode {
                AudioMode::Off => tr(a, "Tắt", "Off"),
                AudioMode::IfPresent => tr(a, "Theo nguồn", "If present"),
                AudioMode::Required => tr(a, "Bắt buộc", "Required"),
            })
            .width(150.)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut mode, AudioMode::Off, tr(a, "Tắt", "Off"));
                ui.selectable_value(
                    &mut mode,
                    AudioMode::IfPresent,
                    tr(a, "Theo nguồn", "If present"),
                );
                ui.add_enabled_ui(crate::settings::Settings::audio_available(), |ui| {
                    ui.selectable_value(
                        &mut mode,
                        AudioMode::Required,
                        tr(
                            a,
                            "Bắt buộc (chưa hỗ trợ 🔒)",
                            "Required (not supported 🔒)",
                        ),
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
                let mono = tr(a, "Mono", "Mono");
                ui.checkbox(&mut a.prefs.export.draft.outputs[index].audio.mono, mono);
            });
        },
    );
    ui.label(
        RichText::new(tr(
            a,
            "Chưa thu âm thanh trong bản này: video không có track tiếng.",
            "Audio is not captured yet, so the file has no audio track.",
        ))
        .size(11.)
        .color(p.warning),
    );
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
        row_label(ui, p, tr(a, "Thư mục", "Folder"));
        ui.label(
            RichText::new(dir.display().to_string())
                .size(11.)
                .color(p.muted),
        );
        if ui.button(tr(a, "Đổi", "Change")).clicked() {
            cmd = Some(Action::PickExportDir(index));
        }
        if ui.button(tr(a, "Mặc định", "Default")).clicked() {
            a.prefs.export.draft.outputs[index].file.dir = None;
        }
    });
    ui.horizontal(|ui| {
        row_label(ui, p, tr(a, "Tiền tố", "Prefix"));
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].file.prefix)
                .desired_width(110.),
        );
        ui.label(tr(a, "Hậu tố", "Suffix"));
        ui.add(
            TextEdit::singleline(&mut a.prefs.export.draft.outputs[index].file.suffix)
                .desired_width(110.),
        );
    });
    ui.horizontal(|ui| {
        row_label(ui, p, tr(a, "Mẫu tên", "Name"));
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
                if ui
                    .button(tr(a, "Dùng WebM + VP9", "Use WebM + VP9"))
                    .clicked()
                {
                    let out = &mut a.prefs.export.draft.outputs[index];
                    out.encode.container = Container::Webm;
                    out.encode.codec = Codec::Vp9;
                    a.export.issues = validate::validate(&a.prefs.export.draft);
                }
            } else if !issue.output.is_empty() && ui.small_button(tr(a, "Sửa", "Fix")).clicked() {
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

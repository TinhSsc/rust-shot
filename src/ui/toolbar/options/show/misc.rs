use super::super::anchor;
use super::defaults::invalid_name_chars;
use crate::ui::toolbar::panels::section_card;
use crate::ui::toolbar::*;

pub(super) fn storage_page(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let mut cmd = None;
    section_card(
        ui,
        vi,
        Icon::Folder,
        t.sec_image_folder,
        Some("storage.image_folder"),
        false,
        false,
        |ui| {
            anchor(ui, "storage.top", |ui| folder_body(ui, p, 0, vi, &mut cmd));
        },
    );
    section_card(
        ui,
        vi,
        Icon::Folder,
        t.sec_video_folder,
        Some("storage.video_folder"),
        false,
        false,
        |ui| {
            folder_body(ui, p, 1, vi, &mut cmd);
        },
    );
    section_card(
        ui,
        vi,
        Icon::Pencil,
        t.sec_file_name,
        None,
        false,
        false,
        |ui| {
            file_name_body(ui, p, pp, vi);
        },
    );
    cmd
}

fn folder_body(ui: &mut Ui, p: &Preferences, index: usize, vi: bool, cmd: &mut Option<Command>) {
    let t = crate::i18n::text(vi);
    ui.label(
        RichText::new(p.directories[index].display().to_string())
            .size(12.)
            .color(theme::panels(ui).text),
    );
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ui.button(t.open_2).clicked() {
            *cmd = Some(Command::Open(p.directories[index].clone()));
        }
        if ui.button(t.change).clicked() {
            *cmd = Some(Command::Pick(index));
        }
    });
}

fn file_name_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    anchor(ui, "storage.template", |ui| {
        ui.label(t.file_name_template);
        ui.add(TextEdit::singleline(&mut p.name_template).desired_width(f32::INFINITY));
        ui.label(
            RichText::new("{prefix} · {session} · {index} · {suffix} · {ext}")
                .size(11.)
                .color(pp.muted),
        );
    });
    text_field_row(ui, t.prefix, &mut p.prefix);
    text_field_row(ui, t.suffix, &mut p.suffix);
    let preview = preview_name(p);
    ui.label(
        RichText::new(format!("{}: {preview}", t.file_name_preview))
            .size(11.5)
            .color(pp.muted),
    );
    if invalid_name_chars(&p.name_template)
        || invalid_name_chars(&p.prefix)
        || invalid_name_chars(&p.suffix)
    {
        ui.label(
            RichText::new(t.invalid_file_name)
                .size(11.5)
                .color(pp.warning),
        );
    }
}

fn text_field_row(ui: &mut Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_sized([150., 26.], TextEdit::singleline(value));
        });
    });
}

pub(super) fn preview_name(p: &Preferences) -> String {
    let stem = crate::core::export::resolve::file_stem(
        &p.name_template,
        &p.prefix,
        "20261224-221500",
        &p.suffix,
        0,
        "rust-shot",
    );
    let ext = if p.format.is_empty() {
        "png"
    } else {
        p.format.as_str()
    };
    format!("{stem}.{ext}")
}

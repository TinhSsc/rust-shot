use super::super::{anchor, collapsing};
use crate::i18n::Text;
use crate::ui::toolbar::*;

pub(super) fn group_4(
    ui: &mut Ui,
    p: &mut Preferences,
    _pp: &theme::Palette,
    vi: bool,
    t: &Text,
    advanced_open: Option<bool>,
) -> Option<Command> {
    let mut cmd = None;
    anchor(ui, "storage.top", |ui| {
        for (i, name) in [t.pictures, t.videos].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.strong(name);
                if ui.button(crate::i18n::text(vi).change).clicked() {
                    cmd = Some(Command::Pick(i))
                }
                if ui.button(crate::i18n::text(vi).open_2).clicked() {
                    cmd = Some(Command::Open(p.directories[i].clone()))
                }
            });
            ui.label(p.directories[i].display().to_string());
        }
    });
    ui.separator();
    anchor(ui, "storage.template", |ui| {
        ui.label(crate::i18n::text(vi).file_name_template);
        ui.add(
            TextEdit::singleline(&mut p.name_template)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(9, 6)),
        );
    });
    ui.label(
        RichText::new("{prefix} · {session} · {index} · {suffix} · {ext}")
            .size(11.)
            .color(_pp.muted),
    );
    collapsing(
        "settings-storage-advanced",
        crate::i18n::text(vi).advanced,
        advanced_open,
    )
    .show(ui, |ui| {
        ui.label(crate::i18n::text(vi).prefix);
        ui.add(
            TextEdit::singleline(&mut p.prefix)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(9, 6)),
        );
        ui.label(crate::i18n::text(vi).suffix);
        ui.add(
            TextEdit::singleline(&mut p.suffix)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(9, 6)),
        );
        ui.label(
            RichText::new(crate::i18n::text(vi).temporary_data_uses_rust_shot_s_session_folder)
                .size(11.)
                .color(_pp.muted),
        );
    });
    cmd
}

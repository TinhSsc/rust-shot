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
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;
    anchor(ui, "storage.top", |ui| {
        for (i, name) in [t.pictures, t.videos].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.strong(name);
                if ui.button(tr("Đổi", "Change")).clicked() {
                    cmd = Some(Command::Pick(i))
                }
                if ui.button(tr("Mở", "Open")).clicked() {
                    cmd = Some(Command::Open(p.directories[i].clone()))
                }
            });
            ui.label(p.directories[i].display().to_string());
        }
    });
    ui.separator();
    anchor(ui, "storage.template", |ui| {
        ui.label(tr("Mẫu tên tệp", "File name template"));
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
        tr("Nâng cao", "Advanced"),
        advanced_open,
    )
    .show(ui, |ui| {
        ui.label(tr("Tiền tố", "Prefix"));
        ui.add(
            TextEdit::singleline(&mut p.prefix)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(9, 6)),
        );
        ui.label(tr("Hậu tố", "Suffix"));
        ui.add(
            TextEdit::singleline(&mut p.suffix)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(9, 6)),
        );
        ui.label(
            RichText::new(tr(
                "Thư mục tạm dùng cấu hình phiên của Rust Shot.",
                "Temporary data uses Rust Shot's session folder.",
            ))
            .size(11.)
            .color(_pp.muted),
        );
    });
    cmd
}

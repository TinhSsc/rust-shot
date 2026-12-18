use crate::i18n::Text;
use crate::ui::toolbar::*;

#[allow(unused_mut)]
pub(super) fn group_4(
    ui: &mut Ui,
    p: &mut Preferences,
    _pp: &theme::Palette,
    vi: bool,
    t: &Text,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;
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
    ui.label(tr("Tiền tố tên tệp", "File prefix"));
    ui.add(
        TextEdit::singleline(&mut p.prefix)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(9, 6)),
    );
    cmd
}

#[allow(unused_mut)]
pub(super) fn group_other(
    ui: &mut Ui,
    _p: &mut Preferences,
    _pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong("rust-shot");
    ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
    ui.label(tr(
        "Ứng dụng chụp màn hình và quay video cho Windows.",
        "Screenshot and video capture app for Windows.",
    ));
    None
}

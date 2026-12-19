use crate::ui::toolbar::*;

pub(super) fn group_other(
    ui: &mut Ui,
    _a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong("rust-shot");
    ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
    ui.label(tr(
        "Ứng dụng chụp màn hình và quay video cho Windows.",
        "Screenshot and video capture app for Windows.",
    ));
    ui.separator();
    let mut cmd = None;
    ui.horizontal(|ui| {
        if ui.button(tr("Chạy ngầm", "Run in background")).clicked() {
            cmd = Some(Command::Hide);
        }
        if ui.button(tr("Thoát ứng dụng", "Quit app")).clicked() {
            cmd = Some(Command::Quit);
        }
    });
    if ui
        .button(tr("Mở thư mục log", "Open logs folder"))
        .clicked()
    {
        if let Ok(dir) = crate::settings::preferences::config() {
            let logs = dir.join("logs");
            let _ = std::fs::create_dir_all(&logs);
            cmd = Some(Command::Open(logs));
        }
    }
    let _ = pp;
    cmd
}

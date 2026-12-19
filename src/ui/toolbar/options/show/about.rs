use super::super::anchor_top;
use crate::core::update::UpdateStatus;
use crate::ui::toolbar::*;

fn status_line(a: &State, pp: &theme::Palette, vi: bool) -> Option<(String, Color32)> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match &a.update.status {
        UpdateStatus::Unavailable => None,
        UpdateStatus::Idle => Some((
            tr("Chưa kiểm tra cập nhật.", "Update not checked yet.").to_owned(),
            pp.muted,
        )),
        UpdateStatus::Checking => Some((
            tr("Đang kiểm tra bản mới…", "Checking for updates…").to_owned(),
            pp.muted,
        )),
        UpdateStatus::UpToDate => Some((
            tr("Bạn đang dùng bản mới nhất.", "You are up to date.").to_owned(),
            pp.muted,
        )),
        UpdateStatus::Available(version) => Some((
            format!("{} {version}", tr("Đã có bản mới:", "Update available:")),
            pp.blue,
        )),
        UpdateStatus::Failed(error) => Some((
            format!(
                "{} ({})",
                tr(
                    "Không kiểm tra được cập nhật",
                    "Could not check for updates"
                ),
                error.code()
            ),
            pp.warning,
        )),
    }
}

fn update_notes(ui: &mut Ui, a: &State, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.label(
        RichText::new(tr(
            "Cập nhật do Windows App Installer quản lý.",
            "Updates are managed by Windows App Installer.",
        ))
        .size(11.)
        .color(pp.muted),
    );
    let note = if a.update.pending_install {
        Some(tr(
            "Sẽ mở bản cập nhật sau khi quay hoặc xuất xong.",
            "The update will open after recording or export finishes.",
        ))
    } else if a.update.install_failed {
        Some(tr(
            "Không mở được Windows App Installer.",
            "Could not open Windows App Installer.",
        ))
    } else {
        None
    };
    if let Some(text) = note {
        ui.label(RichText::new(text).size(11.).color(pp.warning));
    }
}

fn update_link(a: &State, vi: bool) -> String {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match a.update.available_version() {
        Some(version) => format!(
            "{} {version} (.appinstaller)",
            tr("Cài đặt bản", "Install version")
        ),
        None => tr(
            "Mở bản cập nhật (.appinstaller)",
            "Open update (.appinstaller)",
        )
        .to_owned(),
    }
}

pub(super) fn group_other(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    anchor_top(ui, "about.top", |ui| {
        ui.strong("rust-shot");
        ui.label(format!("v{}", a.update.version_label()));
        ui.label(tr(
            "Ứng dụng chụp màn hình và quay video cho Windows.",
            "Screenshot and video capture app for Windows.",
        ));
    });
    if let Some((text, color)) = status_line(a, pp, vi) {
        ui.label(RichText::new(text).size(12.).color(color));
    }
    update_notes(ui, a, pp, vi);
    let mut cmd = None;
    if ui.link(update_link(a, vi)).clicked() {
        cmd = Some(Command::InstallUpdate);
    }
    ui.separator();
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
    cmd
}

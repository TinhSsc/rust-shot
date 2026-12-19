use super::super::anchor_top;
use crate::core::update::UpdateStatus;
use crate::ui::toolbar::*;

fn status_line(a: &State, pp: &theme::Palette, vi: bool) -> Option<(String, Color32)> {
    match &a.update.status {
        UpdateStatus::Unavailable => None,
        UpdateStatus::Idle => Some((
            crate::i18n::text(vi).update_not_checked_yet.to_owned(),
            pp.muted,
        )),
        UpdateStatus::Checking => Some((
            crate::i18n::text(vi).checking_for_updates.to_owned(),
            pp.muted,
        )),
        UpdateStatus::UpToDate => Some((
            crate::i18n::text(vi).you_are_up_to_date.to_owned(),
            pp.muted,
        )),
        UpdateStatus::Available(version) => Some((
            format!("{} {version}", crate::i18n::text(vi).update_available),
            pp.blue,
        )),
        UpdateStatus::Failed(error) => Some((
            format!(
                "{} ({})",
                crate::i18n::text(vi).could_not_check_for_updates,
                error.code()
            ),
            pp.warning,
        )),
    }
}

fn update_notes(ui: &mut Ui, a: &State, pp: &theme::Palette, vi: bool) {
    ui.label(
        RichText::new(crate::i18n::text(vi).updates_are_managed_by_windows_app_installer)
            .size(11.)
            .color(pp.muted),
    );
    let note = if a.update.pending_install {
        Some(crate::i18n::text(vi).the_update_will_open_after_recording_or_export_finishes)
    } else if a.update.install_failed {
        Some(crate::i18n::text(vi).could_not_open_windows_app_installer)
    } else {
        None
    };
    if let Some(text) = note {
        ui.label(RichText::new(text).size(11.).color(pp.warning));
    }
}

fn update_link(a: &State, vi: bool) -> String {
    match a.update.available_version() {
        Some(version) => format!(
            "{} {version} (.appinstaller)",
            crate::i18n::text(vi).install_version
        ),
        None => crate::i18n::text(vi).open_update_appinstaller.to_owned(),
    }
}

pub(super) fn group_other(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    anchor_top(ui, "about.top", |ui| {
        ui.strong("rust-shot");
        ui.label(format!("v{}", a.update.version_label()));
        ui.label(crate::i18n::text(vi).screenshot_and_video_capture_app_for_windows);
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
        if ui.button(crate::i18n::text(vi).run_in_background).clicked() {
            cmd = Some(Command::Hide);
        }
        if ui.button(crate::i18n::text(vi).quit_app).clicked() {
            cmd = Some(Command::Quit);
        }
    });
    if ui.button(crate::i18n::text(vi).open_logs_folder).clicked() {
        if let Ok(dir) = crate::settings::preferences::config() {
            let logs = dir.join("logs");
            let _ = std::fs::create_dir_all(&logs);
            cmd = Some(Command::Open(logs));
        }
    }
    cmd
}

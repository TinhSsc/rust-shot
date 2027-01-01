use super::*;
use crate::core::update::{Distribution, UpdateStatus};

const RELEASES_URL: &str = "https://github.com/TinhSsc/rust-shot/releases";

fn version_row(ui: &mut Ui, p: &theme::Palette, label: &str, value: &str, strong: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.).color(p.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = if strong {
                RichText::new(value).size(15.).strong().color(p.text)
            } else {
                RichText::new(value).size(14.).color(p.text)
            };
            ui.label(text);
        });
    });
}

fn status_block(ui: &mut Ui, a: &State, p: &theme::Palette, t: &crate::i18n::Text) {
    let lang = a.prefs.lang;
    let (title, desc, color) = match &a.update.status {
        UpdateStatus::Unavailable => (
            t.update_unavailable_title,
            t.update_unavailable_desc.to_owned(),
            p.muted,
        ),
        UpdateStatus::Idle => (
            t.update_not_checked_yet,
            t.update_not_checked_desc.to_owned(),
            p.muted,
        ),
        UpdateStatus::Checking => (
            t.checking_for_updates,
            t.update_checking_desc.to_owned(),
            p.muted,
        ),
        UpdateStatus::UpToDate => (
            t.you_are_up_to_date,
            t.update_up_to_date_desc.to_owned(),
            p.muted,
        ),
        UpdateStatus::Available(version) => (
            t.update_new_version,
            format!(
                "{} {}",
                t.update_new_version_ready,
                a.update
                    .available_label()
                    .unwrap_or_else(|| version.to_string())
            ),
            p.blue,
        ),
        UpdateStatus::Failed(error) => (
            t.could_not_check_for_updates,
            crate::i18n::labels::update_error(error.code(), lang).to_owned(),
            p.warning,
        ),
    };
    ui.label(RichText::new(title).size(16.).strong().color(color));
    ui.label(RichText::new(desc).size(12.).color(p.muted));
}

fn checked_line(ui: &mut Ui, a: &State, p: &theme::Palette, t: &crate::i18n::Text) {
    let line = match (a.update.last_success, a.update.last_checked) {
        (Some(at), _) => Some(format!(
            "{}: {}",
            t.update_last_success,
            at.format("%d/%m %H:%M")
        )),
        (None, Some(at)) => Some(format!(
            "{}: {}",
            t.update_last_attempt,
            at.format("%d/%m %H:%M")
        )),
        (None, None) => None,
    };
    if let Some(line) = line {
        ui.label(RichText::new(line).size(11.).color(p.muted));
    }
}

fn version_block(ui: &mut Ui, a: &State, p: &theme::Palette, t: &crate::i18n::Text) {
    let lang = a.prefs.lang;
    version_row(
        ui,
        p,
        t.update_current_version,
        &a.update.version_label(),
        false,
    );
    if let Some(version) = a.update.available_label() {
        version_row(ui, p, t.update_new_version_label, &version, true);
    }
    if let Some(channel) = a.update.channel {
        let label = crate::i18n::labels::update_channel(
            channel == crate::core::update::ChannelKind::Tag,
            lang,
        );
        version_row(ui, p, t.update_channel, label, false);
    }
}

fn action_block(
    ui: &mut Ui,
    a: &State,
    p: &theme::Palette,
    t: &crate::i18n::Text,
    cmd: &mut Option<Command>,
) {
    let checking = matches!(a.update.status, UpdateStatus::Checking);
    if a.update.available_version().is_some() {
        let ready = a.update.install_ready();
        let label = match a.update.distribution {
            Distribution::Portable => t.update_download,
            Distribution::Msix | Distribution::Setup => t.update_now,
        };
        if ui.add_enabled(ready, Button::new(label)).clicked() {
            *cmd = Some(Command::InstallUpdate);
        }
        if a.update.installing {
            ui.label(RichText::new(t.update_installing).size(11.).color(p.muted));
        } else if !ready {
            ui.label(
                RichText::new(t.update_blocked_busy)
                    .size(11.)
                    .color(p.warning),
            );
        }
        if a.update.install_failed {
            let text = match a.update.distribution {
                Distribution::Msix => t.could_not_open_windows_app_installer,
                Distribution::Setup => t.update_install_failed,
                Distribution::Portable => t.update_open_download_failed,
            };
            ui.label(RichText::new(text).size(11.).color(p.warning));
        }
        if ui
            .add_enabled(
                !checking && !a.update.installing,
                Button::new(t.update_check_again),
            )
            .clicked()
        {
            *cmd = Some(Command::CheckUpdate);
        }
    } else {
        let label = match &a.update.status {
            UpdateStatus::Failed(_) => t.update_retry,
            UpdateStatus::UpToDate => t.update_check_again,
            _ => t.update_check,
        };
        let enabled = !checking && !a.update.installing && a.update.channel.is_some();
        if ui.add_enabled(enabled, Button::new(label)).clicked() {
            *cmd = Some(Command::CheckUpdate);
        }
    }
}

fn uninstall_row(
    ui: &mut Ui,
    a: &State,
    p: &theme::Palette,
    t: &crate::i18n::Text,
    cmd: &mut Option<Command>,
) {
    if a.update.distribution == Distribution::Portable {
        ui.label(
            RichText::new(t.portable_no_uninstall)
                .size(11.)
                .color(p.muted),
        );
        return;
    }
    ui.horizontal(|ui| {
        if ui.button(t.update_uninstall).clicked() {
            *cmd = Some(Command::UninstallApp);
        }
        ui.label(
            RichText::new(t.update_uninstall_hint)
                .size(11.)
                .color(p.muted),
        );
    });
}

pub(crate) fn update_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    let t = lang.text();
    let mut cmd = None;
    ui.spacing_mut().item_spacing.y = 6.;
    if close_row(ui, t.update_title, t.close_2) {
        a.panel = if a.update_from_about {
            a.update_from_about = false;
            Panel::Settings
        } else {
            Panel::None
        };
        return None;
    }
    ui.separator();
    status_block(ui, a, &p, t);
    checked_line(ui, a, &p, t);
    ui.separator();
    version_block(ui, a, &p, t);
    if a.update.available_version().is_some() {
        ui.separator();
        ui.label(
            RichText::new(t.update_whats_new)
                .size(13.)
                .strong()
                .color(p.text),
        );
        if ui.link(t.update_view_release).clicked() {
            cmd = Some(Command::OpenUrl(
                a.update
                    .release_url
                    .clone()
                    .unwrap_or_else(|| RELEASES_URL.to_owned()),
            ));
        }
    }
    ui.separator();
    action_block(ui, a, &p, t, &mut cmd);
    ui.separator();
    uninstall_row(ui, a, &p, t, &mut cmd);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(t.selftest).clicked() {
            cmd = Some(Command::SelfTest);
        }
    });
    let footer = match a.update.distribution {
        Distribution::Msix => t.updates_are_managed_by_windows_app_installer,
        Distribution::Setup => t.updates_are_managed_by_velopack,
        Distribution::Portable => t.portable_updates_use_download_link,
    };
    ui.label(RichText::new(footer).size(11.).color(p.muted));
    cmd
}

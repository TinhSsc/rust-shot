use super::super::{anchor_top, collapsing, scroll_target};
use crate::core::update::UpdateStatus;
use crate::ui::toolbar::*;

fn status_line(a: &State, pp: &theme::Palette, vi: bool) -> Option<(String, Color32)> {
    let t = crate::i18n::text(vi);
    let checked = a
        .update
        .last_checked
        .map(|at| format!("{}: {}", t.last_checked, at.format("%d/%m %H:%M")));
    let base = match &a.update.status {
        UpdateStatus::Unavailable => None,
        UpdateStatus::Idle => Some((t.update_not_checked_yet.to_owned(), pp.muted)),
        UpdateStatus::Checking => Some((t.checking_for_updates.to_owned(), pp.muted)),
        UpdateStatus::UpToDate => Some((t.you_are_up_to_date.to_owned(), pp.muted)),
        UpdateStatus::Available(version) => {
            Some((format!("{} {version}", t.update_available), pp.blue))
        }
        UpdateStatus::Failed(error) => Some((
            format!("{} ({})", t.could_not_check_for_updates, error.code()),
            pp.warning,
        )),
    }?;
    let (text, color) = base;
    Some(match checked {
        Some(checked) => (format!("{text} · {checked}"), color),
        None => (text, color),
    })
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

fn reg_string(
    root: windows_sys::Win32::System::Registry::HKEY,
    sub: &str,
    name: &str,
) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, KEY_READ, REG_SZ,
    };
    let sub: Vec<u16> = sub.encode_utf16().chain(std::iter::once(0)).collect();
    let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut key = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return None;
        }
        let mut data = [0u16; 128];
        let mut len = (data.len() * 2) as u32;
        let mut kind = 0u32;
        let ok = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            data.as_mut_ptr() as *mut u8,
            &mut len,
        ) == 0
            && kind == REG_SZ;
        RegCloseKey(key);
        if !ok {
            return None;
        }
        let chars = (len as usize / 2).min(data.len());
        Some(
            String::from_utf16_lossy(&data[..chars])
                .trim_end_matches('\0')
                .to_owned(),
        )
    }
}

fn windows_version() -> String {
    use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    use windows_sys::Win32::System::SystemInformation::{GetVersionExW, OSVERSIONINFOW};
    if let Some(display) = reg_string(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    ) {
        if !display.is_empty() {
            return display;
        }
    }
    let mut info: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
    info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
    if unsafe { GetVersionExW(&mut info) } == 0 {
        return "?".into();
    }
    format!(
        "{}.{} ({})",
        info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber
    )
}

fn data_path() -> String {
    crate::settings::preferences::config()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "?".into())
}

fn diagnostics_text(version: &str, vi: bool) -> String {
    let t = crate::i18n::text(vi);
    format!(
        "rust-shot v{version}\n{}: {}\n{}: {}\n{}: {}",
        t.windows_version,
        windows_version(),
        t.architecture,
        std::env::consts::ARCH,
        t.data_path,
        data_path(),
    )
}

pub(super) fn group_other(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    open_advanced: Option<bool>,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    anchor_top(ui, "about.top", |ui| {
        ui.strong("rust-shot");
        ui.label(format!("v{}", a.update.version_label()));
        ui.label(t.screenshot_and_video_capture_app_for_windows);
    });
    let mut cmd = None;
    let checking = matches!(a.update.status, UpdateStatus::Checking);
    anchor_top(ui, "about.updates", |ui| {
        ui.horizontal(|ui| {
            ui.label(t.update);
            if ui
                .add_enabled(!checking, Button::new(t.check_for_updates))
                .clicked()
            {
                cmd = Some(Command::CheckUpdate);
            }
        });
    });
    if let Some((text, color)) = status_line(a, pp, vi) {
        ui.label(RichText::new(text).size(12.).color(color));
    }
    update_notes(ui, a, pp, vi);
    if ui.link(update_link(a, vi)).clicked() {
        cmd = Some(Command::InstallUpdate);
    }
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(t.hide).clicked() {
            cmd = Some(Command::Hide);
        }
        if ui.button(t.quit_app).clicked() {
            cmd = Some(Command::Quit);
        }
    });
    ui.separator();
    let resp = collapsing("settings-about-advanced", t.advanced, open_advanced).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(t.logs_folder);
            if ui.button(t.open_2).clicked() {
                if let Ok(dir) = crate::settings::preferences::config() {
                    let logs = dir.join("logs");
                    let _ = std::fs::create_dir_all(&logs);
                    cmd = Some(Command::Open(logs));
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(t.copy_diagnostics);
            if ui.button(t.copy).clicked() {
                cmd = Some(Command::CopyText(diagnostics_text(
                    &a.update.version_label(),
                    vi,
                )));
            }
        });
        ui.label(RichText::new(t.technical_info).color(pp.muted).size(11.));
        ui.label(
            RichText::new(format!("{}: {}", t.windows_version, windows_version()))
                .color(pp.muted)
                .size(11.),
        );
        ui.label(
            RichText::new(format!("{}: {}", t.architecture, std::env::consts::ARCH))
                .color(pp.muted)
                .size(11.),
        );
        ui.label(
            RichText::new(format!("{}: {}", t.data_path, data_path()))
                .color(pp.muted)
                .size(11.),
        );
    });
    scroll_target(ui, "about.advanced", resp.header_response.rect);
    cmd
}

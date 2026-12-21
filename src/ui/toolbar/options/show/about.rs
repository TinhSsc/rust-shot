use super::super::{anchor_top, collapsing, scroll_target};
use crate::core::update::UpdateStatus;
use crate::ui::toolbar::*;

const USER_GUIDE_URL: &str = "https://tinhssc.github.io/rust-shot/user-guide";
const SOURCE_URL: &str = "https://github.com/TinhSsc/rust-shot";
const RELEASES_URL: &str = "https://github.com/TinhSsc/rust-shot/releases";
const KOFI_URL: &str = "https://ko-fi.com/V7V51VQORX";
const ISSUES_URL: &str = "https://github.com/TinhSsc/rust-shot/issues";
const LICENSE_URL: &str = "https://github.com/TinhSsc/rust-shot/blob/master/LICENSE";
const FFMPEG_LICENSE_URL: &str = "https://github.com/FFmpeg/FFmpeg/blob/946fcce07b/LICENSE.md";
const FFMPEG_SOURCE_URL: &str = "https://github.com/FFmpeg/FFmpeg/commit/946fcce07b";

fn logo_texture(ui: &mut Ui, px: u32) -> TextureHandle {
    let key = Id::new(("about-logo", px));
    if let Some(tex) = ui.data(|d| d.get_temp::<TextureHandle>(key)) {
        return tex;
    }
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(
        include_str!("../../../../../assets/rust-shot-v2.svg"),
        &Default::default(),
    )
    .expect("brand logo SVG");
    let size = tree.size();
    let mut pixmap = tiny_skia::Pixmap::new(px, px).expect("logo pixmap");
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(px as f32 / size.width(), px as f32 / size.height()),
        &mut pixmap.as_mut(),
    );
    let tex = ui.ctx().load_texture(
        "about-logo",
        ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data()),
        TextureOptions::LINEAR,
    );
    ui.data_mut(|d| d.insert_temp(key, tex.clone()));
    tex
}

fn status_summary(a: &State, vi: bool, pp: &theme::Palette) -> (String, Color32) {
    let t = crate::i18n::text(vi);
    let lang = Language::from_vi(vi);
    let color = match &a.update.status {
        UpdateStatus::Available(_) => pp.blue,
        UpdateStatus::Failed(_) => pp.warning,
        _ => pp.muted,
    };
    let text = match &a.update.status {
        UpdateStatus::Unavailable => t.update_unavailable_title.to_owned(),
        UpdateStatus::Idle => t.update_not_checked_yet.to_owned(),
        UpdateStatus::Checking => t.checking_for_updates.to_owned(),
        UpdateStatus::UpToDate => t.you_are_up_to_date.to_owned(),
        UpdateStatus::Available(version) => format!(
            "{} {}",
            t.update_available,
            a.update
                .available_label()
                .unwrap_or_else(|| version.to_string())
        ),
        UpdateStatus::Failed(error) => format!(
            "{}: {}",
            t.could_not_check_for_updates,
            crate::i18n::labels::update_error(error.code(), lang)
        ),
    };
    (text, color)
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

fn link_row(ui: &mut Ui, label: &str, url: &str, cmd: &mut Option<Command>) {
    ui.horizontal(|ui| {
        if ui.link(label).clicked() {
            *cmd = Some(Command::OpenUrl(url.to_owned()));
        }
    });
}

fn identity_block(ui: &mut Ui, a: &State, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    let lang = Language::from_vi(vi);
    ui.horizontal(|ui| {
        let tex = logo_texture(ui, 56);
        ui.add(Image::new(&tex).fit_to_exact_size(vec2(56., 56.)));
        ui.vertical(|ui| {
            ui.label(RichText::new("Rust Shot").size(18.).strong().color(pp.text));
            let channel = a.update.channel.map(|c| {
                crate::i18n::labels::update_channel(
                    c == crate::core::update::ChannelKind::Tag,
                    lang,
                )
            });
            let version = match channel {
                Some(channel) => format!("v{} · {channel}", a.update.version_label()),
                None => format!("v{}", a.update.version_label()),
            };
            ui.label(RichText::new(version).size(12.).color(pp.muted));
            ui.label(
                RichText::new(t.screenshot_and_video_capture_app_for_windows)
                    .size(12.)
                    .color(pp.muted),
            );
        });
    });
}

fn update_block(ui: &mut Ui, a: &mut State, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    ui.label(
        RichText::new(t.update_software)
            .size(13.)
            .strong()
            .color(pp.text),
    );
    let (summary, color) = status_summary(a, vi, pp);
    ui.label(RichText::new(summary).size(12.).color(color));
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t.update_software_desc)
                .size(11.)
                .color(pp.muted),
        );
        if ui.button(t.update_title).clicked() {
            a.pending_update_panel = false;
            a.panel = Panel::Update;
            a.update_from_about = true;
        }
    });
}

fn support_block(ui: &mut Ui, pp: &theme::Palette, vi: bool, cmd: &mut Option<Command>) {
    let t = crate::i18n::text(vi);
    ui.label(
        RichText::new(t.about_support)
            .size(13.)
            .strong()
            .color(pp.text),
    );
    link_row(ui, t.about_user_guide, USER_GUIDE_URL, cmd);
    ui.horizontal(|ui| {
        if ui.link(t.about_source_code).clicked() {
            *cmd = Some(Command::OpenUrl(SOURCE_URL.to_owned()));
        }
        if ui.link(t.about_support_kofi).clicked() {
            *cmd = Some(Command::OpenUrl(KOFI_URL.to_owned()));
        }
    });
    link_row(ui, t.about_support_kofi, KOFI_URL, cmd);
    link_row(ui, t.about_release_history, RELEASES_URL, cmd);
    link_row(ui, t.about_report_issue, ISSUES_URL, cmd);
    link_row(ui, t.about_license, LICENSE_URL, cmd);
    ui.label(
        RichText::new(t.about_license_name)
            .size(11.)
            .color(pp.muted),
    );
    ui.label(
        RichText::new(t.about_ffmpeg)
            .size(13.)
            .strong()
            .color(pp.text),
    );
    link_row(ui, t.about_ffmpeg_license, FFMPEG_LICENSE_URL, cmd);
    link_row(ui, t.about_ffmpeg_source, FFMPEG_SOURCE_URL, cmd);
    ui.label(RichText::new(t.about_ffmpeg_note).size(11.).color(pp.muted));
}

fn technical_block(
    ui: &mut Ui,
    a: &State,
    pp: &theme::Palette,
    vi: bool,
    cmd: &mut Option<Command>,
) {
    let t = crate::i18n::text(vi);
    ui.horizontal(|ui| {
        ui.label(t.logs_folder);
        if ui.button(t.open_2).clicked() {
            if let Ok(dir) = crate::settings::preferences::config() {
                let logs = dir.join("logs");
                let _ = std::fs::create_dir_all(&logs);
                *cmd = Some(Command::Open(logs));
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(t.copy_diagnostics);
        if ui.button(t.copy).clicked() {
            *cmd = Some(Command::CopyText(diagnostics_text(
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
}

pub(super) fn group_other(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    open_advanced: Option<bool>,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let mut cmd = None;
    anchor_top(ui, "about.top", |ui| identity_block(ui, a, pp, vi));
    ui.separator();
    anchor_top(ui, "about.updates", |ui| update_block(ui, a, pp, vi));
    ui.separator();
    anchor_top(ui, "about.ffmpeg", |ui| {
        super::ffmpeg::block(ui, a, pp, vi, &mut cmd)
    });
    ui.separator();
    anchor_top(ui, "about.support", |ui| {
        support_block(ui, pp, vi, &mut cmd)
    });
    ui.separator();
    let resp =
        collapsing("settings-about-advanced", t.technical_info, open_advanced).show(ui, |ui| {
            technical_block(ui, a, pp, vi, &mut cmd);
        });
    scroll_target(ui, "about.advanced", resp.header_response.rect);
    cmd
}

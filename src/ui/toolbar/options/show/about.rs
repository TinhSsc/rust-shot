use super::super::{anchor_top, collapsing, scroll_target};
use super::about_diag::{data_path, diagnostics_text, windows_version};
use crate::core::update::UpdateStatus;
use crate::ui::toolbar::panels::{card_frame, section_card};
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
    let rgba = crate::platform::identity::icon_rgba(px);
    let tex = ui.ctx().load_texture(
        "about-logo",
        ColorImage::from_rgba_unmultiplied([px as usize, px as usize], &rgba),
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

fn link_row(ui: &mut Ui, label: &str, url: &str, cmd: &mut Option<Command>) {
    if ui.link(label).clicked() {
        *cmd = Some(Command::OpenUrl(url.to_owned()));
    }
}

fn identity_block(ui: &mut Ui, a: &State, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    let lang = Language::from_vi(vi);
    ui.horizontal(|ui| {
        let tex = logo_texture(ui, 52);
        ui.add(Image::new(&tex).fit_to_exact_size(vec2(52., 52.)));
        ui.vertical(|ui| {
            ui.label(RichText::new("Rust Shot").size(17.).strong().color(pp.text));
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
                    .size(11.5)
                    .color(pp.muted),
            );
        });
    });
}

fn update_body(ui: &mut Ui, a: &mut State, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    let (summary, color) = status_summary(a, vi, pp);
    ui.label(RichText::new(summary).size(12.5).color(color));
    ui.label(
        RichText::new(t.update_software_desc)
            .size(11.)
            .color(pp.muted),
    );
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ui.button(t.update_title).clicked() {
            a.pending_update_panel = false;
            a.panel = Panel::Update;
            a.update_from_about = true;
        }
    });
}

fn support_block(ui: &mut Ui, pp: &theme::Palette, vi: bool, cmd: &mut Option<Command>) {
    let t = crate::i18n::text(vi);
    link_row(ui, t.about_user_guide, USER_GUIDE_URL, cmd);
    link_row(ui, t.about_source_code, SOURCE_URL, cmd);
    link_row(ui, t.about_release_history, RELEASES_URL, cmd);
    link_row(ui, t.about_report_issue, ISSUES_URL, cmd);
    link_row(ui, t.about_license, LICENSE_URL, cmd);
    ui.label(
        RichText::new(t.about_license_name)
            .size(11.)
            .color(pp.muted),
    );
}

pub(super) fn about_page(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    open_advanced: Option<bool>,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let mut cmd = None;
    anchor_top(ui, "about.top", |ui| {
        card_frame(ui, |ui| identity_block(ui, a, pp, vi));
    });
    section_card(
        ui,
        vi,
        Icon::Download,
        t.update_software,
        Some("about.updates"),
        false,
        false,
        |ui| {
            update_body(ui, a, pp, vi);
        },
    );
    section_card(
        ui,
        vi,
        Icon::Settings,
        t.ffmpeg_section,
        Some("about.ffmpeg"),
        false,
        false,
        |ui| {
            super::ffmpeg::block(ui, a, pp, vi, &mut cmd);
            ui.horizontal_wrapped(|ui| {
                link_row(ui, t.about_ffmpeg_license, FFMPEG_LICENSE_URL, &mut cmd);
                link_row(ui, t.about_ffmpeg_source, FFMPEG_SOURCE_URL, &mut cmd);
            });
        },
    );
    section_card(
        ui,
        vi,
        Icon::Info,
        t.about_support,
        Some("about.support"),
        false,
        false,
        |ui| {
            support_block(ui, pp, vi, &mut cmd);
            let resp = collapsing("settings-about-advanced", t.technical_info, open_advanced).show(
                ui,
                |ui| {
                    technical_block(ui, a, pp, vi, &mut cmd);
                    link_row(ui, t.about_support_kofi, KOFI_URL, &mut cmd);
                },
            );
            scroll_target(ui, "about.advanced", resp.header_response.rect);
        },
    );
    cmd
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

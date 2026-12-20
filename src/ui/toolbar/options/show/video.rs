use super::super::{anchor, collapsing, combo, scroll_target, slider};
use crate::ui::toolbar::*;

pub(super) fn group_2(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
) -> Option<Command> {
    let mut cmd = None;
    anchor(ui, "video.top", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([90., 28.], Label::new(crate::i18n::text(vi).source_rate));
            for f in [30, 60] {
                ui.selectable_value(&mut p.video.fps, f, format!("{f} FPS"));
            }
        });
    });
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).show_pointer,
        p.video.show_cursor,
    ) {
        p.video.show_cursor = !p.video.show_cursor;
    }
    slider(
        ui,
        crate::i18n::text(vi).countdown,
        &mut p.video.countdown_secs,
        0..=10,
        " s",
    );
    ui.separator();
    anchor(ui, "video.audio", |ui| {
        if !crate::settings::Settings::audio_available() {
            ui.label(
                RichText::new(
                    crate::i18n::text(vi)
                        .audio_not_supported_microphone_and_system_audio_are_not_captured_in_this_build,
                )
                .size(12.)
                .color(pp.muted),
            );
            return;
        }
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            Some(Icon::Mic),
            crate::i18n::text(vi).microphone,
            p.video.mic,
        ) {
            p.video.mic = !p.video.mic;
        }
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            crate::i18n::text(vi).system_audio,
            p.video.system_audio,
        ) {
            p.video.system_audio = !p.video.system_audio;
        }
    });
    ui.separator();
    anchor(ui, "video.quality", |ui| quality_row(ui, p, vi));
    let count = p.export.applied_outputs().max(1);
    anchor(ui, "video.export", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} · {count} {}",
                crate::i18n::text(vi).per_recording,
                crate::i18n::text(vi).file_s
            ));
            if ui.button(crate::i18n::text(vi).configure_export).clicked() {
                cmd = Some(Command::OpenExport);
            }
        });
    });
    let resp = collapsing(
        "settings-video-advanced",
        crate::i18n::text(vi).advanced,
        advanced_open,
    )
    .show(ui, |ui| {
        anchor(ui, "video.keep", |ui| keep_row(ui, p, vi));
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            crate::i18n::text(vi).multiple_sources,
            p.video.multi_source,
        ) {
            p.video.multi_source = !p.video.multi_source;
        }
    });
    scroll_target(ui, "video.advanced", resp.header_response.rect);
    cmd
}

fn quality_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    ui.horizontal(|ui| {
        ui.label(crate::i18n::text(vi).quick_quality);
        for q in ["saving", "standard", "high", "very-high"] {
            let label = match q {
                "saving" => crate::i18n::text(vi).saving_2,
                "standard" => crate::i18n::text(vi).standard,
                "high" => crate::i18n::text(vi).high,
                _ => crate::i18n::text(vi).very_high,
            };
            ui.selectable_value(&mut p.video.quality, q.into(), label);
        }
    });
}

fn keep_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    ui.horizontal(|ui| {
        ui.label(crate::i18n::text(vi).keep_source_after_export);
        combo("keep-source")
            .selected_text(match p.keep_source {
                crate::settings::preferences::KeepSource::Off => crate::i18n::text(vi).off_2,
                crate::settings::preferences::KeepSource::Day1 => crate::i18n::text(vi).s_1_day,
                crate::settings::preferences::KeepSource::Day7 => crate::i18n::text(vi).s_7_days,
                crate::settings::preferences::KeepSource::Day30 => crate::i18n::text(vi).s_30_days,
                crate::settings::preferences::KeepSource::Manual => crate::i18n::text(vi).manual,
            })
            .width(130.)
            .show_ui(ui, |ui| {
                use crate::settings::preferences::KeepSource::*;
                for (v, label) in [
                    (Off, crate::i18n::text(vi).off_2),
                    (Day1, crate::i18n::text(vi).s_1_day),
                    (Day7, crate::i18n::text(vi).s_7_days),
                    (Day30, crate::i18n::text(vi).s_30_days),
                    (Manual, crate::i18n::text(vi).manual),
                ] {
                    ui.selectable_value(&mut p.keep_source, v, label);
                }
            });
    });
}

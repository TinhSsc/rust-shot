use super::super::{anchor, collapsing, combo, scroll_target, slider};
use crate::ui::toolbar::*;

pub(super) fn group_2(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
    test: &mut crate::features::recording::audio::AudioTest,
    recording: bool,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let mut cmd = None;
    anchor(ui, "video.top", |ui| {
        ui.label(RichText::new(t.recording_section).strong().size(13.));
        source_rate_row(ui, p, pp, vi);
        if crate::ui::toolbar::panels::toggle_row(ui, pp, None, t.show_pointer, p.video.show_cursor)
        {
            p.video.show_cursor = !p.video.show_cursor;
        }
        slider(ui, t.countdown, &mut p.video.countdown_secs, 0..=10, " s");
    });
    ui.separator();
    anchor(ui, "video.audio", |ui| {
        ui.label(RichText::new(t.audio_section).strong().size(13.));
        if !crate::settings::Settings::audio_available() {
            ui.label(
                RichText::new(
                    t.audio_not_supported_microphone_and_system_audio_are_not_captured_in_this_build,
                )
                .size(12.)
                .color(pp.muted),
            );
            return;
        }
        audio_source(ui, p, pp, vi, test, recording, true);
        ui.separator();
        audio_source(ui, p, pp, vi, test, recording, false);
    });
    ui.separator();
    anchor(ui, "video.quality", |ui| {
        ui.label(RichText::new(t.export_section).strong().size(13.));
        quality_row(ui, p, vi);
        intermediate_row(ui, p, pp, vi);
    });
    let count = p.export.draft.enabled_count().max(1);
    let mut formats: Vec<&'static str> = Vec::new();
    let mut ratios: Vec<String> = Vec::new();
    for out in p.export.draft.enabled() {
        let format = out.encode.container.label();
        if !formats.contains(&format) {
            formats.push(format);
        }
        let ratio = crate::core::export::frame::output_ratio(out);
        let ratio = if ratio == "source" {
            t.source_frame.to_owned()
        } else if ratio == "custom" {
            crate::core::export::catalog::ratio_label(out.width, out.height)
        } else {
            ratio
        };
        if !ratios.contains(&ratio) {
            ratios.push(ratio);
        }
    }
    let summary = format!(
        "{} · {count} {} · {} · {}",
        t.per_recording,
        t.file_s,
        formats.join("/"),
        ratios.join(", ")
    );
    anchor(ui, "video.export", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(summary);
            if ui.button(t.configure_export).clicked() {
                cmd = Some(Command::OpenExport);
            }
        });
    });
    anchor(ui, "video.split", |ui| {
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            t.audio_split_track,
            p.video.split_track,
        ) {
            p.video.split_track = !p.video.split_track;
        }
        ui.label(RichText::new(t.split_track_hint).size(11.).color(pp.muted));
    });
    let resp = collapsing("settings-video-advanced", t.advanced, advanced_open).show(ui, |ui| {
        anchor(ui, "video.keep", |ui| keep_row(ui, p, vi));
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            t.multiple_sources,
            p.video.multi_source,
        ) {
            p.video.multi_source = !p.video.multi_source;
        }
    });
    scroll_target(ui, "video.advanced", resp.header_response.rect);
    cmd
}

#[allow(clippy::too_many_arguments)]
fn audio_source(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    test: &mut crate::features::recording::audio::AudioTest,
    recording: bool,
    mic: bool,
) {
    use crate::features::recording::audio::{Source, TestState};
    let t = crate::i18n::text(vi);
    test.tick();
    let (enabled, device, volume, label, test_label) = if mic {
        (
            &mut p.video.mic,
            &mut p.video.mic_device,
            &mut p.video.mic_volume,
            t.microphone,
            t.audio_test_mic,
        )
    } else {
        (
            &mut p.video.system_audio,
            &mut p.video.system_device,
            &mut p.video.system_volume,
            t.system_audio,
            t.audio_test_system,
        )
    };
    let source = if mic { Source::Mic } else { Source::System };
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, label, *enabled) {
        *enabled = !*enabled;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if mic {
                t.audio_input_device
            } else {
                t.audio_output_device
            })
            .size(12.)
            .color(pp.muted),
        );
        combo(if mic {
            "audio-mic-device"
        } else {
            "audio-sys-device"
        })
        .selected_text(device_name(ui, source, device.as_deref(), t))
        .width(150.)
        .show_ui(ui, |ui| {
            ui.selectable_value(device, None, t.default);
            for d in cached_devices(ui, source) {
                ui.selectable_value(device, Some(d.id.clone()), d.name);
            }
        });
        ui.label(RichText::new(t.volume).size(12.).color(pp.muted));
        ui.add(
            Slider::new(volume, 0..=100)
                .suffix("%")
                .show_value(true)
                .max_decimals(0),
        );
    });
    ui.add_enabled_ui(!recording, |ui| {
        ui.horizontal(|ui| {
            let active = test.source == source && test.state != TestState::Idle;
            match test.state {
                TestState::Recording if active => {
                    ui.label(
                        RichText::new(format!(
                            "{} · {:02}:{:02}",
                            t.audio_test_recording,
                            (test.elapsed_secs() as u64) / 60,
                            (test.elapsed_secs() as u64) % 60
                        ))
                        .size(12.)
                        .color(pp.text),
                    );
                    if ui.button(t.audio_test_stop).clicked() {
                        test.stop_record();
                    }
                }
                TestState::Ready | TestState::Playing | TestState::Paused if active => {
                    ui.label(RichText::new(t.audio_test_ready).size(12.).color(pp.text));
                    let play = if test.state == TestState::Playing {
                        t.audio_test_pause
                    } else {
                        t.audio_test_play
                    };
                    if ui.button(play).clicked() {
                        if test.state == TestState::Playing {
                            test.pause();
                        } else {
                            test.play();
                        }
                    }
                    if ui.button(t.audio_test_again).clicked() {
                        test.start_record(source, device.as_deref(), *volume);
                    }
                    if ui.button(t.audio_test_delete).clicked() {
                        test.clear();
                    }
                }
                _ => {
                    if ui.button(test_label).clicked() {
                        test.start_record(source, device.as_deref(), *volume);
                    }
                    ui.label(RichText::new(t.audio_test_limit).size(11.).color(pp.muted));
                }
            }
        });
        if test.source == source && test.state != TestState::Idle {
            let elapsed = test.elapsed_secs();
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(160., 8.), Sense::hover());
                ui.painter().rect_filled(rect, 4, pp.well);
                let w = rect.width() * (elapsed / 10.).clamp(0., 1.);
                if w > 0. {
                    ui.painter().rect_filled(
                        Rect::from_min_size(rect.min, vec2(w, rect.height())),
                        4,
                        pp.blue,
                    );
                }
                ui.label(
                    RichText::new(format!("{:02}:{:02} / 00:10", elapsed as u64, 0))
                        .size(11.)
                        .color(pp.muted),
                );
            });
        }
    });
}
#[derive(Clone)]
struct CachedDevices {
    at: std::time::Instant,
    list: Vec<crate::features::recording::audio::AudioDevice>,
}

fn cached_devices(
    ui: &Ui,
    source: crate::features::recording::audio::Source,
) -> Vec<crate::features::recording::audio::AudioDevice> {
    let key = Id::new(("audio-devices", source));
    let now = std::time::Instant::now();
    if let Some(c) = ui.data(|d| d.get_temp::<CachedDevices>(key)) {
        if now.duration_since(c.at) < std::time::Duration::from_secs(3) {
            return c.list;
        }
    }
    let list = crate::features::recording::audio::list_devices(source);
    ui.data_mut(|d| {
        d.insert_temp(
            key,
            CachedDevices {
                at: now,
                list: list.clone(),
            },
        )
    });
    list
}

fn device_name(
    ui: &Ui,
    source: crate::features::recording::audio::Source,
    id: Option<&str>,
    t: &crate::i18n::Text,
) -> String {
    match id {
        None => t.default.to_owned(),
        Some(id) => cached_devices(ui, source)
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.name)
            .unwrap_or_else(|| t.default.to_owned()),
    }
}
fn source_rate_row(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    const PRESETS: [u32; 5] = [24, 30, 60, 120, 144];
    let custom = !PRESETS.contains(&p.video.fps);
    let selected = if custom {
        t.source_rate_custom.to_owned()
    } else {
        format!("{} FPS", p.video.fps)
    };
    ui.horizontal_wrapped(|ui| {
        ui.add_sized([90., 28.], Label::new(t.source_rate));
        let mut picked: Option<u32> = None;
        combo("source-rate")
            .selected_text(selected)
            .width(120.)
            .show_ui(ui, |ui| {
                for f in PRESETS {
                    if ui
                        .selectable_label(p.video.fps == f, format!("{f} FPS"))
                        .clicked()
                    {
                        picked = Some(f);
                    }
                }
                if ui.selectable_label(custom, t.source_rate_custom).clicked() {
                    picked = Some(if custom { p.video.fps } else { 60 });
                }
            });
        if let Some(f) = picked {
            p.video.fps = f.clamp(1, 240);
            p.export.draft.set_quality(
                None,
                p.export.draft.common_quality(),
                None,
                p.video.fps.max(1),
            );
        }
        if custom {
            let mut fps = p.video.fps;
            if ui
                .add(DragValue::new(&mut fps).range(1..=240).speed(1.))
                .changed()
            {
                p.video.fps = fps;
            }
            ui.label("FPS");
        }
    });
    if p.video.fps > 60 {
        ui.label(
            RichText::new(t.source_rate_hint)
                .size(11.)
                .color(pp.warning),
        );
    }
}

fn quality_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    use crate::core::export::Quality;
    let fps = p.video.fps.max(1);
    let t = crate::i18n::text(vi);
    let current = p.export.draft.common_quality();
    let selected = current.label(vi).to_owned();
    let mut picked: Option<Quality> = None;
    ui.horizontal(|ui| {
        ui.label(t.quick_quality);
        combo("quick-quality")
            .selected_text(selected)
            .width(150.)
            .show_ui(ui, |ui| {
                for q in Quality::all_quick() {
                    if ui.selectable_label(current == q, q.label(vi)).clicked() {
                        picked = Some(q);
                    }
                }
                if ui
                    .selectable_label(current == Quality::Custom, Quality::Custom.label(vi))
                    .clicked()
                {
                    picked = Some(Quality::Custom);
                }
            });
    });
    if let Some(q) = picked {
        p.export.draft.set_quality(None, q, None, fps);
    }
}

fn intermediate_row(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    use crate::core::export::Intermediate;
    let t = crate::i18n::text(vi);
    ui.horizontal(|ui| {
        ui.label(t.intermediate_quality);
        let mut picked = p.video.intermediate;
        combo("intermediate")
            .selected_text(p.video.intermediate.label(vi))
            .width(140.)
            .show_ui(ui, |ui| {
                for i in Intermediate::all() {
                    ui.selectable_value(&mut picked, i, i.label(vi));
                }
            });
        if picked != p.video.intermediate {
            p.video.intermediate = picked;
        }
    });
    if p.video.intermediate != Intermediate::Fast {
        ui.label(
            RichText::new(t.intermediate_warning)
                .size(11.)
                .color(pp.warning),
        );
    }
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

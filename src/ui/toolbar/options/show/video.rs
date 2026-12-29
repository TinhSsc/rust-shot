use super::super::{anchor, slider};
use super::{video_blocks, video_outputs};
use crate::ui::toolbar::panels::{collapsible_card, combo, combo_row, section_card, toggle_row};
use crate::ui::toolbar::*;

pub(super) fn video_page(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
    recording: bool,
) -> Option<Command> {
    if a.video_draft_base.is_none() {
        a.video_draft_base = Some(a.prefs.export.draft.clone());
    }
    let pending = video_blocks::draft_dirty(a);
    let t = crate::i18n::text(vi);
    section_card(
        ui,
        vi,
        Icon::Video,
        t.sec_smoothness,
        Some("video.smooth"),
        false,
        false,
        |ui| {
            anchor(ui, "video.top", |ui| {
                video_blocks::source_rate_row(ui, a, pp, vi)
            });
            video_outputs::shared(ui, a, vi);
            slider(
                ui,
                t.countdown,
                &mut a.prefs.video.countdown_secs,
                0..=10,
                " s",
            );
            anchor(ui, "video.pointer", |ui| {
                toggle(ui, pp, t.show_pointer, &mut a.prefs.video.show_cursor)
            });
        },
    );
    let mut test = std::mem::take(&mut a.audio_test);
    audio_card(ui, a, pp, vi, &mut test, recording);
    a.audio_test = test;
    let mut cmd = if pending {
        video_blocks::draft_bar(ui, a, pp, vi)
    } else {
        None
    };
    cmd = cmd.or(anchor(ui, "video.export", |ui| {
        anchor(ui, "video.quality", |ui| {
            video_outputs::outputs_card(ui, a, pp, vi)
        })
    }));
    collapsible_card(
        ui,
        "settings-video-advanced",
        t.advanced,
        "video.advanced",
        advanced_open,
        |ui| {
            video_blocks::intermediate_row(ui, a, vi);
            anchor(ui, "video.keep", |ui| keep_row(ui, &mut a.prefs, vi));
            use crate::core::export::RunMode;
            let mode = &mut a.prefs.export.draft.mode;
            let mut queued = *mode == RunMode::Deferred;
            if ui.checkbox(&mut queued, t.export_after_stop).changed() {
                *mode = if queued {
                    RunMode::Deferred
                } else {
                    RunMode::Auto
                };
            }
            if ui.button(t.export_options).clicked() {
                cmd = Some(Command::OpenExport(ExportView::Advanced));
            }
            toggle(ui, pp, t.multiple_sources, &mut a.prefs.video.multi_source);
        },
    );
    if !pending && video_blocks::draft_dirty(a) {
        let fps = a.source_fps();
        let area = a.bar_source();
        let export = &mut a.prefs.export;
        let valid = area.is_none_or(|r| {
            crate::core::export::validate::validate_source(
                &export.draft,
                (r.w.max(2) as u32, r.h.max(2) as u32),
                fps,
            )
            .iter()
            .all(|issue| !issue.is_error())
        });
        if valid && export.apply().is_empty() {
            a.video_draft_base = Some(export.draft.clone());
        }
    }
    cmd
}

fn audio_card(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    test: &mut crate::features::recording::audio::AudioTest,
    recording: bool,
) {
    let t = crate::i18n::text(vi);
    let available = crate::settings::Settings::audio_available();
    section_card(
        ui,
        vi,
        Icon::Mic,
        t.audio_section,
        Some("video.audio"),
        false,
        false,
        |ui| {
            if !available {
                ui.label(
                RichText::new(t.audio_not_supported_microphone_and_system_audio_are_not_captured_in_this_build)
                    .size(12.)
                    .color(pp.muted),
            );
            }
            ui.add_enabled_ui(available, |ui| {
                audio_source(ui, &mut a.prefs, pp, vi, test, recording, true);
                ui.separator();
                audio_source(ui, &mut a.prefs, pp, vi, test, recording, false);
                if a.prefs.video.mic && a.prefs.video.system_audio {
                    ui.separator();
                    toggle(ui, pp, t.audio_split_track, &mut a.prefs.video.split_track);
                    ui.label(RichText::new(t.split_track_hint).size(11.).color(pp.muted));
                }
            });
        },
    );
}

fn audio_source(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    test: &mut crate::features::recording::audio::AudioTest,
    recording: bool,
    mic: bool,
) {
    let t = crate::i18n::text(vi);
    let mut enabled = if mic {
        p.video.mic
    } else {
        p.video.system_audio
    };
    let label = if mic { t.microphone } else { t.system_audio };
    if toggle_row(ui, pp, None, label, enabled) {
        enabled = !enabled;
        use crate::features::recording::audio::Source;
        let source = if mic { Source::Mic } else { Source::System };
        if !enabled && test.source == source {
            test.clear();
        }
        if mic {
            p.video.mic = enabled;
        } else {
            p.video.system_audio = enabled;
        }
    }
    if enabled {
        let device_label = if mic {
            t.audio_input_device
        } else {
            t.audio_output_device
        };
        ui.collapsing(device_label, |ui| {
            audio_device_row(ui, vi, p, mic);
            let mut volume = if mic {
                p.video.mic_volume
            } else {
                p.video.system_volume
            };
            slider(ui, t.volume, &mut volume, 0..=100, "%");
            if mic {
                p.video.mic_volume = volume;
            } else {
                p.video.system_volume = volume;
            }
            let device = if mic {
                p.video.mic_device.clone()
            } else {
                p.video.system_device.clone()
            };
            audio_test_area(ui, pp, t, test, mic, device.as_deref(), volume, recording);
        });
    }
}

fn audio_device_row(ui: &mut Ui, vi: bool, p: &mut Preferences, mic: bool) {
    use crate::features::recording::audio::Source;
    let t = crate::i18n::text(vi);
    let source = if mic { Source::Mic } else { Source::System };
    let mut device = if mic {
        p.video.mic_device.clone()
    } else {
        p.video.system_device.clone()
    };
    let label = if mic {
        t.audio_input_device
    } else {
        t.audio_output_device
    };
    ui.label(
        RichText::new(label)
            .size(11.5)
            .color(theme::panels(ui).muted),
    );
    let width = ui.available_width();
    combo(if mic {
        "audio-mic-device"
    } else {
        "audio-sys-device"
    })
    .selected_text(device_name(ui, source, device.as_deref(), t))
    .width(width)
    .show_ui(ui, |ui| {
        ui.selectable_value(&mut device, None, t.default);
        for d in cached_devices(ui, source) {
            ui.selectable_value(&mut device, Some(d.id.clone()), d.name);
        }
    });
    if mic {
        p.video.mic_device = device;
    } else {
        p.video.system_device = device;
    }
}

#[allow(clippy::too_many_arguments)]
fn audio_test_area(
    ui: &mut Ui,
    pp: &theme::Palette,
    t: &crate::i18n::Text,
    test: &mut crate::features::recording::audio::AudioTest,
    mic: bool,
    device: Option<&str>,
    volume: u8,
    recording: bool,
) {
    use crate::features::recording::audio::{Source, TestState};
    let source = if mic { Source::Mic } else { Source::System };
    test.tick();
    let active = test.source == source && test.state != TestState::Idle;
    ui.add_enabled_ui(!recording, |ui| {
        ui.horizontal_wrapped(|ui| match test.state {
            TestState::Recording if active => {
                let secs = test.elapsed_secs() as u64;
                ui.label(format!(
                    "{} · {:02}:{:02}",
                    t.audio_test_recording,
                    secs / 60,
                    secs % 60
                ));
                if ui.button(t.audio_test_stop).clicked() {
                    test.stop_record();
                }
            }
            TestState::Ready | TestState::Playing | TestState::Paused if active => {
                let play = if test.state == TestState::Playing {
                    t.audio_test_pause
                } else {
                    t.audio_test_play
                };
                if ui.button(play).clicked() {
                    if test.state == TestState::Playing {
                        test.pause()
                    } else {
                        test.play()
                    }
                }
                if ui.button(t.audio_test_again).clicked() {
                    test.start_record(source, device, volume);
                }
                if ui.button(t.audio_test_delete).clicked() {
                    test.clear();
                }
            }
            _ => {
                let label = if mic {
                    t.audio_test_mic
                } else {
                    t.audio_test_system
                };
                if ui.button(label).clicked() {
                    test.start_record(source, device, volume);
                }
                ui.label(RichText::new(t.audio_test_limit).size(11.).color(pp.muted));
            }
        });
    });
    if active {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
        ui.painter().rect_filled(rect, 3, pp.well);
        let w = rect.width() * (test.elapsed_secs() / 10.).clamp(0., 1.);
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(w, rect.height())),
            3,
            pp.blue,
        );
    }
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
    use crate::features::recording::audio::list_devices;
    let key = Id::new(("audio-devices", source));
    let now = std::time::Instant::now();
    if let Some(c) = ui.data(|d| d.get_temp::<CachedDevices>(key)) {
        if now.duration_since(c.at) < std::time::Duration::from_secs(3) {
            return c.list;
        }
    }
    let list = list_devices(source);
    ui.data_mut(|d| {
        d.insert_temp(
            key,
            CachedDevices {
                at: now,
                list: list.clone(),
            },
        );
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

fn keep_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    use crate::settings::preferences::KeepSource::*;
    let t = crate::i18n::text(vi);
    let label = |v| match v {
        Off => t.off_2,
        Day1 => t.s_1_day,
        Day7 => t.s_7_days,
        Day30 => t.s_30_days,
        Manual => t.manual,
    };
    let items = [Off, Day1, Day7, Day30, Manual]
        .into_iter()
        .map(|v| (v, label(v).to_owned()))
        .collect();
    combo_row(
        ui,
        "keep-source",
        t.keep_source_after_export,
        &mut p.keep_source,
        150.,
        items,
    );
}

fn toggle(ui: &mut Ui, pp: &theme::Palette, label: &str, value: &mut bool) {
    if toggle_row(ui, pp, None, label, *value) {
        *value = !*value;
    }
}

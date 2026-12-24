use super::super::{anchor, collapsing, combo, scroll_target, slider};
use crate::ui::toolbar::*;

fn close_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    ui.horizontal(|ui| {
        ui.label(crate::i18n::text(vi).when_closing);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            combo("on-close")
                .selected_text(match p.on_close {
                    crate::settings::preferences::CloseAction::Hide => {
                        crate::i18n::text(vi).hide_to_tray
                    }
                    crate::settings::preferences::CloseAction::Quit => {
                        crate::i18n::text(vi).quit_app
                    }
                })
                .width(150.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut p.on_close,
                        crate::settings::preferences::CloseAction::Hide,
                        crate::i18n::text(vi).hide_to_tray,
                    );
                    ui.selectable_value(
                        &mut p.on_close,
                        crate::settings::preferences::CloseAction::Quit,
                        crate::i18n::text(vi).quit_app,
                    );
                });
        });
    });
    let desc = match p.on_close {
        crate::settings::preferences::CloseAction::Hide => crate::i18n::text(vi).close_hide_desc,
        crate::settings::preferences::CloseAction::Quit => crate::i18n::text(vi).close_quit_desc,
    };
    ui.label(RichText::new(desc).size(11.).color(theme::panels(ui).muted));
}

fn icons_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    use crate::settings::preferences::IconVisibility;
    let label = |v: IconVisibility| {
        let t = crate::i18n::text(vi);
        match v {
            IconVisibility::Both => t.icons_both,
            IconVisibility::Taskbar => t.icons_taskbar,
            IconVisibility::Tray => t.icons_tray,
            IconVisibility::None => t.icons_none,
        }
    };
    ui.horizontal(|ui| {
        ui.label(crate::i18n::text(vi).icon_visibility);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            combo("icon-visibility")
                .selected_text(label(p.icon_visibility))
                .width(150.)
                .show_ui(ui, |ui| {
                    for option in [
                        IconVisibility::Both,
                        IconVisibility::Taskbar,
                        IconVisibility::Tray,
                        IconVisibility::None,
                    ] {
                        ui.selectable_value(&mut p.icon_visibility, option, label(option));
                    }
                });
        });
    });
    let desc = {
        let t = crate::i18n::text(vi);
        match p.icon_visibility {
            IconVisibility::Both => t.icons_both_desc,
            IconVisibility::Taskbar => t.icons_taskbar_desc,
            IconVisibility::Tray => t.icons_tray_desc,
            IconVisibility::None => t.icons_none_desc,
        }
    };
    ui.label(RichText::new(desc).size(11.).color(theme::panels(ui).muted));
}

/// Group "Cửa sổ và ứng dụng": icon visibility, close behaviour, always on top and Windows startup.
pub(super) fn window_app_group(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    ui.label(
        RichText::new(crate::i18n::text(vi).window_app_group)
            .strong()
            .size(13.),
    );
    anchor(ui, "general.icons", |ui| icons_row(ui, p, vi));
    anchor(ui, "general.close", |ui| close_row(ui, p, vi));
    anchor(ui, "general.topmost", |ui| {
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            crate::i18n::text(vi).always_on_top,
            p.always_on_top,
        ) {
            p.always_on_top = !p.always_on_top;
        }
    });
    anchor(ui, "general.startup", |ui| {
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            crate::i18n::text(vi).start_with_windows,
            p.startup,
        ) {
            p.startup = !p.startup;
        }
    });
    None
}

fn launch_row(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    collapsing(
        "settings-general-launch",
        crate::i18n::text(vi).advanced,
        None,
    )
    .show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(crate::i18n::text(vi).on_launch);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                combo("on-launch")
                    .selected_text(match p.on_launch {
                        crate::settings::preferences::LaunchAction::Nothing => {
                            crate::i18n::text(vi).do_nothing
                        }
                        crate::settings::preferences::LaunchAction::Photo => {
                            crate::i18n::text(vi).capture_photo
                        }
                        crate::settings::preferences::LaunchAction::Video => {
                            crate::i18n::text(vi).record_video_2
                        }
                    })
                    .width(160.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Nothing,
                            crate::i18n::text(vi).do_nothing,
                        );
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Photo,
                            crate::i18n::text(vi).capture_photo,
                        );
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Video,
                            crate::i18n::text(vi).record_video_2,
                        );
                    });
            });
        });
        anchor(ui, "general.self_capture", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                crate::i18n::text(vi).self_capture,
                p.allow_self_capture,
            ) {
                p.allow_self_capture = !p.allow_self_capture;
            }
            ui.label(
                RichText::new(crate::i18n::text(vi).self_capture_hint)
                    .size(11.)
                    .color(pp.muted),
            );
        });
    });
}

pub(super) fn reset_confirm(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let id = Id::new("reset-settings-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    if asking {
        ui.label(
            RichText::new(
                crate::i18n::text(vi)
                    .restore_defaults_files_running_sessions_and_personal_templates_are_kept,
            )
            .size(12.)
            .color(pp.muted),
        );
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::text(vi).cancel_2).clicked() {
                ui.data_mut(|d| d.insert_temp(id, false));
            }
            if ui.button(crate::i18n::text(vi).restore).clicked() {
                let dirs = p.directories.clone();
                let templates = std::mem::take(&mut p.export.templates);
                *p = Preferences::default();
                p.directories = dirs;
                p.export.templates = templates;
                ui.data_mut(|d| d.insert_temp(id, false));
            }
        });
    } else if ui.button(crate::i18n::text(vi).restore_defaults).clicked() {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
}

pub(super) fn group_0(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    anchor(ui, "general.top", |ui| {
        ui.horizontal(|ui| {
            ui.label(crate::i18n::text(vi).language);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let vi_lang = Language::Vi.text().lang_vi;
                let en_lang = Language::En.text().lang_en;
                combo("lang")
                    .selected_text(if p.lang == Language::Vi {
                        vi_lang
                    } else {
                        en_lang
                    })
                    .width(140.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut p.lang, Language::Vi, vi_lang);
                        ui.selectable_value(&mut p.lang, Language::En, en_lang);
                    });
            });
        });
    });
    launch_row(ui, p, pp, vi);
    ui.separator();
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).remember_nav_position,
        p.remember_position,
    ) {
        p.remember_position = !p.remember_position;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).remember_selected_area,
        p.remember_area,
    ) {
        p.remember_area = !p.remember_area;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).remember_last_mode,
        p.remember_mode,
    ) {
        p.remember_mode = !p.remember_mode;
    }
    None
}

pub(super) fn group_1(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
) -> Option<Command> {
    anchor(ui, "photo.top", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([90., 28.], Label::new(crate::i18n::text(vi).format));
            for f in ["png", "jpg", "webp"] {
                ui.selectable_value(&mut p.format, f.into(), f.to_uppercase());
            }
        });
    });
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).auto_save,
        p.save_image,
    ) {
        p.save_image = !p.save_image;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).copy_to_clipboard,
        p.copy,
    ) {
        p.copy = !p.copy;
    }
    if !p.save_image && !p.copy {
        ui.label(
            RichText::new(crate::i18n::text(vi).keep_the_image_to_save_or_copy_manually)
                .size(12.)
                .color(pp.warning),
        );
    }
    slider(ui, crate::i18n::text(vi).delay, &mut p.delay, 0..=10, " s");
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).capture_cursor,
        p.cursor_photo,
    ) {
        p.cursor_photo = !p.cursor_photo;
    }
    let resp = collapsing(
        "settings-photo-advanced",
        crate::i18n::text(vi).advanced,
        advanced_open,
    )
    .show(ui, |ui| {
        anchor(ui, "photo.release", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                crate::i18n::text(vi).capture_on_release,
                p.capture_on_release,
            ) {
                p.capture_on_release = !p.capture_on_release;
            }
        });
        anchor(ui, "photo.clipboard", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                crate::i18n::text(vi).protect_clipboard,
                p.clipboard_protect,
            ) {
                p.clipboard_protect = !p.clipboard_protect;
            }
        });
        anchor(ui, "photo.snap", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                crate::i18n::text(vi).snap_to_windows,
                p.effects.snap,
            ) {
                p.effects.snap = !p.effects.snap;
            }
        });
        if p.format != "png" {
            photo_quality_row(ui, p, vi);
        }
    });
    scroll_target(ui, "photo.advanced", resp.header_response.rect);
    None
}

fn photo_quality_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let t = crate::i18n::text(vi);
    const PRESETS: [u8; 4] = [80, 90, 95, 100];
    let custom = !PRESETS.contains(&p.quality);
    let selected = if custom {
        t.custom_quality.to_owned()
    } else {
        format!("{}%", p.quality)
    };
    ui.horizontal(|ui| {
        ui.label(t.quality);
        let mut picked: Option<u8> = None;
        combo("photo-quality")
            .selected_text(selected)
            .width(120.)
            .show_ui(ui, |ui| {
                for q in PRESETS {
                    if ui
                        .selectable_label(p.quality == q, format!("{q}%"))
                        .clicked()
                    {
                        picked = Some(q);
                    }
                }
                if ui.selectable_label(custom, t.custom_quality).clicked() {
                    picked = Some(if custom { p.quality } else { 90 });
                }
            });
        if let Some(q) = picked {
            p.quality = q;
        }
        if custom {
            ui.add(
                Slider::new(&mut p.quality, 1..=100)
                    .suffix("%")
                    .show_value(true),
            );
        }
    });
}

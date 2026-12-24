use super::super::anchor;
use crate::ui::toolbar::panels::combo_row;
use crate::ui::toolbar::*;

fn close_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    use crate::settings::preferences::CloseAction;
    let t = crate::i18n::text(vi);
    anchor(ui, "general.close", |ui| {
        combo_row(
            ui,
            "on-close",
            t.when_closing,
            &mut p.on_close,
            150.,
            vec![
                (CloseAction::Quit, t.quit_app.to_owned()),
                (CloseAction::Hide, t.hide_to_tray.to_owned()),
            ],
        );
        let desc = match p.on_close {
            CloseAction::Hide => t.close_hide_desc,
            CloseAction::Quit => t.close_quit_desc,
        };
        ui.label(RichText::new(desc).size(11.).color(theme::panels(ui).muted));
    });
}

fn icons_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    use crate::settings::preferences::IconVisibility as I;
    let t = crate::i18n::text(vi);
    let label = |v: I| match v {
        I::Both => t.icons_both,
        I::Taskbar => t.icons_taskbar,
        I::Tray => t.icons_tray,
        I::None => t.icons_none,
    };
    let items = [I::Both, I::Taskbar, I::Tray, I::None]
        .into_iter()
        .map(|v| (v, label(v).to_owned()))
        .collect();
    anchor(ui, "general.icons", |ui| {
        combo_row(
            ui,
            "icon-visibility",
            t.icon_visibility,
            &mut p.icon_visibility,
            150.,
            items,
        );
        let desc = match p.icon_visibility {
            I::Both => t.icons_both_desc,
            I::Taskbar => t.icons_taskbar_desc,
            I::Tray => t.icons_tray_desc,
            I::None => t.icons_none_desc,
        };
        ui.label(RichText::new(desc).size(11.).color(theme::panels(ui).muted));
    });
}

pub(super) fn general_app_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    combo_row(
        ui,
        "lang",
        t.language,
        &mut p.lang,
        150.,
        vec![
            (Language::Vi, t.lang_vi.to_owned()),
            (Language::En, t.lang_en.to_owned()),
        ],
    );
    icons_row(ui, p, vi);
    close_row(ui, p, vi);
    anchor(ui, "general.topmost", |ui| {
        toggle(ui, pp, t.always_on_top, &mut p.always_on_top)
    });
    anchor(ui, "general.startup", |ui| {
        toggle(ui, pp, t.start_with_windows, &mut p.startup)
    });
}

pub(super) fn general_memory_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    toggle(ui, pp, t.remember_nav_position, &mut p.remember_position);
    toggle(ui, pp, t.remember_selected_area, &mut p.remember_area);
    toggle(ui, pp, t.remember_last_mode, &mut p.remember_mode);
}

pub(super) fn general_advanced_body(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) {
    use crate::settings::preferences::LaunchAction as L;
    let t = crate::i18n::text(vi);
    anchor(ui, "general.launch", |ui| {
        combo_row(
            ui,
            "on-launch",
            t.on_launch,
            &mut p.on_launch,
            150.,
            vec![
                (L::Nothing, t.do_nothing.to_owned()),
                (L::Photo, t.capture_photo.to_owned()),
                (L::Video, t.record_video_2.to_owned()),
            ],
        );
    });
    anchor(ui, "general.self_capture", |ui| {
        toggle(ui, pp, t.self_capture, &mut p.allow_self_capture);
        ui.label(RichText::new(t.self_capture_hint).size(11.).color(pp.muted));
    });
}

fn toggle(ui: &mut Ui, pp: &theme::Palette, label: &str, value: &mut bool) {
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, label, *value) {
        *value = !*value;
    }
}

pub(super) fn reset_confirm(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    let id = Id::new("reset-settings-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    if asking {
        ui.label(
            RichText::new(
                t.restore_defaults_files_running_sessions_and_personal_templates_are_kept,
            )
            .size(12.)
            .color(pp.muted),
        );
        ui.horizontal(|ui| {
            if ui.button(t.cancel_2).clicked() {
                ui.data_mut(|d| d.insert_temp(id, false));
            }
            if ui.button(t.restore).clicked() {
                let dirs = p.directories.clone();
                let templates = std::mem::take(&mut p.export.templates);
                *p = Preferences::default();
                p.directories = dirs;
                p.export.templates = templates;
                ui.data_mut(|d| d.insert_temp(id, false));
            }
        });
    } else {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(t.restore_defaults).clicked() {
                ui.data_mut(|d| d.insert_temp(id, true));
            }
        });
    }
}

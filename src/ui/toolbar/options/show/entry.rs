use super::super::{anchor, anchor_top, arm_scroll, PAGE_NOTIFICATIONS};
use super::{
    about::*, appearance::*, defaults, effects::*, groups::*, misc::*, photo::*, video::*,
};
use crate::ui::toolbar::panels::{collapsible_card, section_card};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let jump = a.settings_jump.take();
    arm_scroll(ui, jump);
    let open =
        |section: SettingsSection| jump.is_some_and(|j| j.section == section).then_some(true);
    let vi = a.prefs.lang == Language::Vi;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    if a.group != 2 {
        a.video_draft_base = None;
    }
    if a.group == SHORTCUTS_GROUP {
        let page = a.shortcuts_page;
        return anchor_top(ui, "shortcuts.top", |ui| page.and_then(|page| page(ui, a)));
    }
    match a.group {
        0 => general_page(
            ui,
            a,
            &pp,
            vi,
            open(SettingsSection::Effects),
            open(SettingsSection::GeneralAdvanced),
        ),
        1 => {
            photo_page(
                ui,
                &mut a.prefs,
                &pp,
                vi,
                open(SettingsSection::PhotoAdvanced),
            );
            None
        }
        2 => {
            let recording = a.status.is_some_and(|s| !s.stopped);
            let multi_before = a.prefs.video.multi_source;
            let cmd = video_page(
                ui,
                a,
                &pp,
                vi,
                open(SettingsSection::VideoAdvanced),
                recording,
            );
            if a.prefs.video.multi_source != multi_before {
                a.set_multi_region(a.prefs.video.multi_source);
            }
            cmd
        }
        3 => storage_page(ui, &mut a.prefs, &pp, vi),
        PAGE_NOTIFICATIONS => {
            notifications_page(ui, &mut a.prefs, &pp, vi);
            None
        }
        _ => about_page(ui, a, &pp, vi, open(SettingsSection::AboutAdvanced)),
    }
}

fn general_page(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    effects_open: Option<bool>,
    advanced_open: Option<bool>,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let app = section_card(
        ui,
        vi,
        Icon::Window,
        t.sec_app,
        Some("general.top"),
        defaults::app_modified(&a.prefs),
        true,
        |ui| {
            anchor(ui, "general.window", |ui| {
                general_app_body(ui, &mut a.prefs, pp, vi)
            });
        },
    );
    if app {
        defaults::reset_app(&mut a.prefs);
    }
    let appearance = section_card(
        ui,
        vi,
        Icon::Sliders,
        t.search_appearance,
        Some("general.appearance"),
        defaults::appearance_modified(&a.prefs),
        true,
        |ui| appearance_body(ui, &mut a.prefs, pp, vi),
    );
    if appearance {
        defaults::reset_appearance(&mut a.prefs);
    }
    let memory = section_card(
        ui,
        vi,
        Icon::History,
        t.sec_memory,
        Some("general.memory"),
        defaults::memory_modified(&a.prefs),
        true,
        |ui| {
            general_memory_body(ui, &mut a.prefs, pp, vi);
        },
    );
    if memory {
        defaults::reset_memory(&mut a.prefs);
    }
    collapsible_card(
        ui,
        "settings-general-effects",
        t.sec_effects,
        "general.effects",
        effects_open,
        |ui| {
            effects_body(ui, &mut a.prefs, pp, vi);
        },
    );
    collapsible_card(
        ui,
        "settings-general-advanced",
        t.advanced,
        "general.advanced",
        advanced_open,
        |ui| {
            general_advanced_body(ui, &mut a.prefs, pp, vi);
        },
    );
    reset_confirm(ui, &mut a.prefs, pp, vi);
    None
}

fn notifications_page(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    section_card(
        ui,
        vi,
        Icon::Bell,
        t.sec_display,
        Some("notifications.display"),
        false,
        false,
        |ui| {
            anchor(ui, "notifications.top", |ui| {
                notifications_display_body(ui, p, pp, vi);
            });
        },
    );
    section_card(
        ui,
        vi,
        Icon::Volume,
        t.sounds,
        Some("notifications.sounds"),
        false,
        false,
        |ui| {
            sounds_body(ui, p, pp, vi);
        },
    );
}

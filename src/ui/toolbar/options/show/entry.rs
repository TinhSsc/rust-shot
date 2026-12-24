use super::super::{anchor_top, arm_scroll, collapsing, scroll_target};
use super::{about::*, appearance::*, effects::*, groups::*, misc::*, video::*};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let jump = a.settings_jump.take();
    arm_scroll(ui, jump);
    let open =
        |section: SettingsSection| jump.is_some_and(|j| j.section == section).then_some(true);
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    if a.group == SHORTCUTS_GROUP {
        let page = a.shortcuts_page;
        return anchor_top(ui, "shortcuts.top", |ui| page.and_then(|page| page(ui, a)));
    }
    match a.group {
        0 => {
            let p = &mut a.prefs;
            let cmd = group_0(ui, p, &pp, vi);
            ui.separator();
            anchor_top(ui, "general.appearance", |ui| {
                group_6(ui, p, &pp, vi);
            });
            ui.separator();
            anchor_top(ui, "general.notices", |ui| {
                group_7(ui, p, &pp, vi);
            });
            ui.separator();
            let resp = collapsing(
                "settings-general-effects",
                crate::i18n::text(vi).effects_and_sounds,
                open(SettingsSection::Effects),
            )
            .show(ui, |ui| {
                group_10(ui, p, &pp, vi);
            });
            scroll_target(ui, "general.effects", resp.header_response.rect);
            ui.separator();
            anchor_top(ui, "general.window", |ui| {
                window_app_group(ui, p, &pp, vi);
            });
            ui.separator();
            reset_confirm(ui, p, &pp, vi);
            cmd
        }
        1 => group_1(
            ui,
            &mut a.prefs,
            &pp,
            vi,
            open(SettingsSection::PhotoAdvanced),
        ),
        2 => {
            let recording = a.status.is_some_and(|s| !s.stopped);
            let mut test = std::mem::take(&mut a.audio_test);
            let multi_before = a.prefs.video.multi_source;
            let cmd = group_2(
                ui,
                &mut a.prefs,
                &pp,
                vi,
                open(SettingsSection::VideoAdvanced),
                &mut test,
                recording,
            );
            a.audio_test = test;
            if a.prefs.video.multi_source != multi_before {
                a.set_multi_region(a.prefs.video.multi_source);
            }
            cmd
        }
        3 => group_4(
            ui,
            &mut a.prefs,
            &pp,
            vi,
            t,
            open(SettingsSection::StorageAdvanced),
        ),
        _ => group_other(ui, a, &pp, vi, open(SettingsSection::AboutAdvanced)),
    }
}

use super::super::{anchor_top, arm_scroll, collapsing, scroll_target};
use super::{about::*, appearance::*, effects::*, groups::*, misc::*, video::*};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let jump = a.settings_jump.take();
    arm_scroll(ui, jump);
    let open = |section: SettingsSection| jump.is_some_and(|j| j.section == section).then_some(true);
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    if a.group == SHORTCUTS_GROUP {
        let page = a.shortcuts_page;
        return anchor_top(ui, "shortcuts.top", |ui| {
            page.and_then(|page| page(ui, a))
        });
    }
    let p = &mut a.prefs;
    match a.group {
        0 => {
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
            let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
            let resp = collapsing(
                "settings-general-effects",
                tr("Hiệu ứng và âm báo", "Effects and sounds"),
                open(SettingsSection::Effects),
            )
            .show(ui, |ui| {
                group_10(ui, p, &pp, vi);
            });
            scroll_target(ui, "general.effects", resp.header_response.rect);
            ui.separator();
            reset_confirm(ui, p, &pp, vi);
            cmd
        }
        1 => group_1(
            ui,
            p,
            &pp,
            vi,
            open(SettingsSection::PhotoAdvanced),
        ),
        2 => group_2(
            ui,
            p,
            &pp,
            vi,
            open(SettingsSection::VideoAdvanced),
        ),
        3 => group_4(
            ui,
            p,
            &pp,
            vi,
            t,
            open(SettingsSection::StorageAdvanced),
        ),
        _ => group_other(ui, a, &pp, vi),
    }
}

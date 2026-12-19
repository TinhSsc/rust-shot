use super::{about::*, appearance::*, effects::*, groups::*, misc::*, video::*};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    if a.group == SHORTCUTS_GROUP {
        return a.shortcuts_page.and_then(|page| page(ui, a));
    }
    let p = &mut a.prefs;
    match a.group {
        0 => {
            let cmd = group_0(ui, p, &pp, vi);
            ui.separator();
            group_6(ui, p, &pp, vi);
            ui.separator();
            group_7(ui, p, &pp, vi);
            ui.separator();
            let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
            CollapsingHeader::new(tr("Hiệu ứng và âm báo", "Effects and sounds"))
                .default_open(false)
                .show(ui, |ui| {
                    group_10(ui, p, &pp, vi);
                });
            ui.separator();
            reset_confirm(ui, p, &pp, vi);
            cmd
        }
        1 => group_1(ui, p, &pp, vi),
        2 => group_2(ui, p, &pp, vi),
        3 => group_4(ui, p, &pp, vi, t),
        _ => group_other(ui, a, &pp, vi),
    }
}

use super::{about::*, appearance::*, effects::*, groups::*, misc::*, video::*};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    if a.group == 4 {
        return a.shortcuts_page.and_then(|page| page(ui, a));
    }
    if a.group == 6 {
        return group_other(ui, a, &pp, vi);
    }
    let p = &mut a.prefs;
    match a.group {
        0 => group_0(ui, p, &pp, vi),
        1 => group_1(ui, p, &pp, vi),
        2 => group_2(ui, p, &pp, vi),
        3 => group_4(ui, p, &pp, vi, t),
        5 => {
            let mut cmd = group_6(ui, p, &pp, vi);
            ui.separator();
            group_7(ui, p, &pp, vi);
            ui.separator();
            cmd = group_10(ui, p, &pp, vi).or(cmd);
            cmd
        }
        _ => group_other(ui, a, &pp, vi),
    }
}

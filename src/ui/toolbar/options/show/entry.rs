use super::{effects::*, groups::*, misc::*};
use crate::ui::toolbar::*;

pub(crate) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let p = &mut a.prefs;
    let pp = theme::panels(ui);
    ui.spacing_mut().slider_width = 105.;
    match a.group {
        0 => group_0(ui, p, &pp, vi),
        1 => group_1(ui, p, &pp, vi),
        2 => group_2(ui, p, &pp, vi),
        3 => group_3(ui, p, &pp, vi),
        4 => group_4(ui, p, &pp, vi, t),
        5 => a.shortcuts_page.and_then(|page| page(ui, a)),
        6 => group_6(ui, p, &pp, vi),
        7 => group_7(ui, p, &pp, vi),
        8 => group_8(ui, p, &pp, vi),
        10 => group_10(ui, p, &pp, vi),
        _ => group_other(ui, p, &pp, vi),
    }
}

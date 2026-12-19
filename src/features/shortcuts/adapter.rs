use super::ui::{self as sc_ui, Ctx};
use crate::ui::toolbar::{Command, State};
use eframe::egui::{Context, Ui};

fn ctx(a: &mut State) -> Ctx<'_> {
    Ctx {
        prefs: &mut a.prefs,
        sc: &mut a.sc,
        sc_errors: &a.sc_errors,
    }
}

pub fn page(ui: &mut Ui, a: &mut State) -> Option<Command> {
    sc_ui::page(ui, &mut ctx(a));
    None
}

pub fn poll(a: &mut State, ctx: &Context) {
    sc_ui::poll(&mut self::ctx(a), ctx);
}

pub fn tick(a: &mut State) -> bool {
    sc_ui::tick(&mut ctx(a))
}

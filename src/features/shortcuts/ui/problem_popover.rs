use super::*;
use crate::platform::open;

pub(crate) fn problem_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Option<Binding>,
    problem: Problem,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    problem_heading(ui, p, vi, staged, problem);
    let reserved = match problem {
        Problem::Reserved(r) => Some(r.detail()),
        _ => None,
    };
    if reserved.is_some() {
        problem_note(ui, p, vi);
    }
    ui.add_space(6.);
    problem_actions(ui, a, p, vi, id, reserved)
}

fn problem_heading(
    ui: &mut Ui,
    p: &theme::Palette,
    vi: bool,
    staged: Option<Binding>,
    problem: Problem,
) {
    title_danger(ui, p, crate::i18n::text(vi).this_combination_cannot_be_used);
    if let Some(binding) = staged {
        chips(ui, p, binding);
    }
    ui.label(RichText::new(problem.text(vi)).size(11.5).color(p.muted));
}

fn problem_note(ui: &mut Ui, p: &theme::Palette, vi: bool) {
    ui.label(
        RichText::new(
            crate::i18n::text(vi)
                .open_windows_settings_to_change_or_turn_off_this_key_then_try_again,
        )
        .size(11.)
        .color(p.muted),
    );
}

#[allow(clippy::too_many_arguments)]
fn problem_actions(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    vi: bool,
    id: Id,
    reserved: Option<&'static str>,
) -> bool {
    let mut close = false;
    ui.horizontal_wrapped(|ui| {
        if let Some(detail) = reserved {
            if ui
                .add(
                    Button::new(
                        RichText::new(crate::i18n::text(vi).open_windows_settings)
                            .size(11.5)
                            .color(p.on_accent),
                    )
                    .fill(p.blue),
                )
                .clicked()
            {
                if !open::uri(open::settings_uri(detail)) {
                    crate::logging::event("OPEN", "windows-settings-failed");
                }
                close = true;
            }
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).pick_another).size(11.5))
            .clicked()
        {
            a.sc.popover = None;
            start_capture(a, id);
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).cancel_2).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

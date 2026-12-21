use super::*;

pub(crate) fn popover_body(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, pop: Popover) {
    let close = match pop {
        Popover::Conflict {
            id,
            staged,
            other,
            enable,
        } => conflict_popover(ui, a, p, id, staged, other, enable),
        Popover::RestoreConflict { id, staged, other } => {
            restore_popover(ui, a, p, id, staged, other)
        }
        Popover::External {
            id,
            staged,
            retry,
            all,
            taken,
        } => external_popover(ui, a, p, id, staged, retry, all, taken),
        Popover::Warn {
            id,
            staged,
            problem,
        } => warn_popover(ui, a, p, id, staged, problem),
        Popover::Problem {
            id,
            staged,
            problem,
        } => problem_popover(ui, a, p, id, staged, problem),
        Popover::WindowsConflict {
            id,
            staged,
            reserved,
        } => windows_conflict_popover(ui, a, p, id, staged, reserved),
    };
    if close {
        a.sc.popover = None;
        a.sc.retry_id = None;
        a.sc.pending_all = false;
    }
}

fn conflict_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    other: Id,
    enable: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    title(ui, p, crate::i18n::text(vi).shortcut_already_in_use);
    chips(ui, p, staged);
    ui.label(
        RichText::new(crate::i18n::text(vi).currently_assigned_to)
            .size(11.5)
            .color(p.muted),
    );
    ui.add_space(4.);
    who(ui, p, a, other);
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(crate::i18n::text(vi).go_to).size(11.5))
            .clicked()
        {
            goto(a, other);
        }
        if ui
            .add(
                Button::new(
                    RichText::new(crate::i18n::text(vi).overwrite)
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            overwrite_now(a, id, other, staged, enable);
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

fn restore_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    other: Id,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    title(ui, p, crate::i18n::text(vi).shortcut_already_in_use);
    chips(ui, p, staged);
    ui.label(
        RichText::new(crate::i18n::text(vi).currently_assigned_to)
            .size(11.5)
            .color(p.muted),
    );
    ui.add_space(4.);
    who(ui, p, a, other);
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(crate::i18n::text(vi).go_to).size(11.5))
            .clicked()
        {
            goto(a, other);
        }
        if ui
            .add(
                Button::new(
                    RichText::new(crate::i18n::text(vi).overwrite)
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            overwrite_now(a, id, other, staged, false);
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

fn warn_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    problem: Problem,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    let heading = match problem {
        Problem::AltGr => crate::i18n::text(vi).may_match_altgr,
        _ => crate::i18n::text(vi).common_shortcut,
    };
    title(ui, p, heading);
    chips(ui, p, staged);
    ui.label(RichText::new(problem.text(vi)).size(11.5).color(p.muted));
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(
                Button::new(
                    RichText::new(crate::i18n::text(vi).assign_anyway)
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            assign_now(a, id, staged);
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

fn windows_conflict_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    reserved: &'static str,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    title(ui, p, crate::i18n::text(vi).windows_shortcut_in_use);
    chips(ui, p, staged);
    ui.label(
        RichText::new(format!(
            "{} · {}",
            reserved,
            crate::i18n::text(vi).windows_shortcut_override_note
        ))
        .size(11.5)
        .color(p.muted),
    );
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(
                Button::new(
                    RichText::new(crate::i18n::text(vi).replace_windows_shortcut)
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            override_now(a, id, staged);
            close = true;
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).enter_another_shortcut).size(11.5))
            .clicked()
        {
            a.sc.popover = None;
            start_capture(a, id);
            close = true;
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).skip_for_now).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

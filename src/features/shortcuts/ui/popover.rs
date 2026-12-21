use super::*;

pub(crate) fn external_message(vi: bool, all: bool, taken: bool) -> &'static str {
    if !taken {
        return crate::i18n::text(vi).cannot_register_this_combination;
    }
    if all {
        crate::i18n::text(vi).restore_all_is_incomplete_this_default_is_held_by_windows_or_another_app_go_to_the_shortcut_to_turn_it_off_or_change_it_or_pick_another_key
    } else {
        crate::i18n::text(vi).windows_or_another_application_may_already_use_this_combination
    }
}

pub(crate) fn external_actions(
    ui: &mut Ui,
    a: &mut Ctx,
    id: Id,
    staged: Binding,
    all: bool,
    taken: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(crate::i18n::text(vi).go_to).size(11.5))
            .clicked()
        {
            goto(a, id);
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).turn_off).size(11.5))
            .clicked()
        {
            a.prefs.shortcuts.get_mut(id).enabled = false;
            a.sc.popover = None;
            if all {
                restore_all_now(a);
            } else {
                a.sc.pending_all = false;
                toast(a, ToastKind::Disabled { id }, None);
                close = true;
            }
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).retry_2).size(11.5))
            .clicked()
        {
            a.sc.retry_id = Some(id);
            if all {
                a.sc.pending_all = true;
            }
            assign_now(a, id, staged);
        }
        if ui
            .button(RichText::new(crate::i18n::text(vi).pick_another).size(11.5))
            .clicked()
        {
            a.sc.popover = None;
            start_capture(a, id);
            if all {
                a.sc.pending_all = true;
            }
        }
        if taken
            && ui
                .button(RichText::new(crate::i18n::text(vi).prioritize_rust_shot).size(11.5))
                .on_hover_text(crate::i18n::text(vi).prioritize_note)
                .clicked()
        {
            override_now(a, id, staged);
            close = true;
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn external_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    retry: bool,
    all: bool,
    taken: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    title_danger(
        ui,
        p,
        crate::i18n::text(vi).this_shortcut_cannot_be_registered,
    );
    chips(ui, p, staged);
    ui.label(
        RichText::new(external_message(vi, all, taken))
            .size(11.5)
            .color(p.muted),
    );
    if taken {
        ui.label(
            RichText::new(crate::i18n::text(vi).cannot_identify_shortcut_owner)
                .size(11.)
                .color(p.muted),
        );
    }
    if retry {
        ui.label(
            RichText::new(crate::i18n::text(vi).still_unavailable)
                .size(11.)
                .color(p.danger),
        );
    }
    ui.add_space(6.);
    external_actions(ui, a, id, staged, all, taken)
}

use super::*;

pub(crate) fn toast(a: &mut Ctx, kind: ToastKind, before: Option<sc::Shortcuts>) {
    let until = Instant::now() + Duration::from_secs(5);
    a.sc.undo = before.as_ref().map(|before| Undo {
        before: before.clone(),
        until,
    });
    a.sc.toast = Some(Toast {
        kind,
        before,
        until,
    });
}

pub(crate) fn toast_text(a: &Ctx, toast: &Toast) -> String {
    let lang = a.prefs.lang;
    match toast.kind {
        ToastKind::Assigned { id, key } => {
            crate::i18n::messages::toast_assigned(lang, &key.text(), action_name(a, id))
        }
        ToastKind::Cleared { id } => crate::i18n::messages::toast_cleared(lang, action_name(a, id)),
        ToastKind::Disabled { id } => {
            crate::i18n::messages::toast_disabled(lang, action_name(a, id))
        }
        ToastKind::Overwritten { from, to, key } => crate::i18n::messages::toast_moved(
            lang,
            &key.text(),
            action_name(a, from),
            action_name(a, to),
        ),
        ToastKind::Restored { id } => {
            crate::i18n::messages::toast_restored(lang, action_name(a, id))
        }
        ToastKind::RestoredAll => lang.text().toast_defaults_restored.to_owned(),
        ToastKind::Undone => lang.text().undone.to_owned(),
    }
}

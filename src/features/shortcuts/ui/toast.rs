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
    match toast.kind {
        ToastKind::Assigned { id, key } => a
            .prefs
            .tr(
                &format!("Đã gán {} cho {}.", key.text(), action_name(a, id)),
                &format!("{} assigned to {}.", key.text(), action_name(a, id)),
            )
            .to_owned(),
        ToastKind::Cleared { id } => a
            .prefs
            .tr(
                &format!("Đã xóa phím tắt của {}.", action_name(a, id)),
                &format!("Cleared the shortcut for {}.", action_name(a, id)),
            )
            .to_owned(),
        ToastKind::Disabled { id } => a
            .prefs
            .tr(
                &format!("Đã tắt phím tắt của {}.", action_name(a, id)),
                &format!("Turned off the shortcut for {}.", action_name(a, id)),
            )
            .to_owned(),
        ToastKind::Overwritten { from, to, key } => a
            .prefs
            .tr(
                &format!(
                    "Đã chuyển {} từ {} sang {}.",
                    key.text(),
                    action_name(a, from),
                    action_name(a, to)
                ),
                &format!(
                    "Moved {} from {} to {}.",
                    key.text(),
                    action_name(a, from),
                    action_name(a, to)
                ),
            )
            .to_owned(),
        ToastKind::Restored { id } => a
            .prefs
            .tr(
                &format!("Đã khôi phục mặc định cho {}.", action_name(a, id)),
                &format!("Default restored for {}.", action_name(a, id)),
            )
            .to_owned(),
        ToastKind::RestoredAll => a
            .prefs
            .tr(
                "Đã khôi phục phím tắt mặc định.",
                "Default shortcuts restored.",
            )
            .to_owned(),
        ToastKind::Undone => a.prefs.tr("Đã hoàn tác.", "Undone.").to_owned(),
    }
}

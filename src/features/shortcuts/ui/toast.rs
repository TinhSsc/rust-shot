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
    let (vi_text, en_text) = match toast.kind {
        ToastKind::Assigned { id, key } => (
            format!("Đã gán {} cho {}.", key.text(), action_name(a, id)),
            format!("{} assigned to {}.", key.text(), action_name(a, id)),
        ),
        ToastKind::Cleared { id } => (
            format!("Đã xóa phím tắt của {}.", action_name(a, id)),
            format!("Cleared the shortcut for {}.", action_name(a, id)),
        ),
        ToastKind::Disabled { id } => (
            format!("Đã tắt phím tắt của {}.", action_name(a, id)),
            format!("Turned off the shortcut for {}.", action_name(a, id)),
        ),
        ToastKind::Overwritten { from, to, key } => (
            format!(
                "Đã chuyển {} từ {} sang {}.",
                key.text(),
                action_name(a, from),
                action_name(a, to)
            ),
            format!(
                "Moved {} from {} to {}.",
                key.text(),
                action_name(a, from),
                action_name(a, to)
            ),
        ),
        ToastKind::Restored { id } => (
            format!("Đã khôi phục mặc định cho {}.", action_name(a, id)),
            format!("Default restored for {}.", action_name(a, id)),
        ),
        ToastKind::RestoredAll => (
            "Đã khôi phục phím tắt mặc định.".into(),
            "Default shortcuts restored.".into(),
        ),
        ToastKind::Undone => ("Đã hoàn tác.".into(), "Undone.".into()),
    };
    if a.prefs.lang == Language::Vi {
        vi_text
    } else {
        en_text
    }
}

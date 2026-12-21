use super::*;

pub fn assign_now(a: &mut Ctx, id: Id, binding: Binding) {
    let change = if a.sc.pending_all {
        let base = ops::restore_all(&a.prefs.shortcuts);
        let mut after = base.after;
        let enabled = a.prefs.shortcuts.get(id).enabled;
        let origin = if sc::default_text(id).and_then(Binding::parse) == Some(binding) {
            sc::Origin::Default
        } else {
            sc::Origin::Custom
        };
        after.set(id, Some(binding), origin);
        after.get_mut(id).enabled = enabled;
        ops::Change {
            before: base.before,
            after,
        }
    } else {
        ops::assign(&a.prefs.shortcuts, id, binding)
    };
    a.prefs.shortcuts = change.after;
    a.sc.popover = None;
    toast(
        a,
        ToastKind::Assigned { id, key: binding },
        Some(change.before),
    );
}

pub fn override_windows_now(a: &mut Ctx, id: Id, binding: Binding) {
    a.sc.pending_all = false;
    let mut change = ops::assign(&a.prefs.shortcuts, id, binding);
    change.after.set_override(id, binding, sc::Origin::Custom);
    change.after.get_mut(id).enabled = true;
    a.prefs.shortcuts = change.after;
    a.sc.popover = None;
    toast(
        a,
        ToastKind::Assigned { id, key: binding },
        Some(change.before),
    );
}

pub fn clear_now(a: &mut Ctx, id: Id) {
    a.sc.pending_all = false;
    if a.prefs.shortcuts.get(id).key.is_none() {
        return;
    }
    let change = ops::clear(&a.prefs.shortcuts, id);
    a.prefs.shortcuts = change.after;
    a.sc.popover = None;
    toast(a, ToastKind::Cleared { id }, Some(change.before));
}

pub fn overwrite_now(a: &mut Ctx, id: Id, other: Id, binding: Binding, enable: bool) {
    a.sc.pending_all = false;
    let change = ops::overwrite(&a.prefs.shortcuts, id, other, binding);
    a.prefs.shortcuts = change.after;
    if enable {
        a.prefs.shortcuts.get_mut(id).enabled = true;
    }
    a.sc.popover = None;
    toast(
        a,
        ToastKind::Overwritten {
            from: other,
            to: id,
            key: binding,
        },
        Some(change.before),
    );
}

pub fn restore_now(a: &mut Ctx, id: Id) {
    if a.prefs.shortcuts.is_default(id) {
        a.prefs.shortcuts.get_mut(id).origin = sc::Origin::Default;
        return;
    }
    let Some(default) = sc::default_text(id).and_then(Binding::parse) else {
        clear_now(a, id);
        return;
    };
    if let Some(other) = conflict::conflict_with(&a.prefs.shortcuts, id, default) {
        a.sc.popover = Some(Popover::RestoreConflict {
            id,
            staged: default,
            other,
        });
        return;
    }
    let change = ops::restore(&a.prefs.shortcuts, id);
    a.prefs.shortcuts = change.after;
    a.sc.popover = None;
    toast(a, ToastKind::Restored { id }, Some(change.before));
}

pub fn restore_all_now(a: &mut Ctx) {
    let change = ops::restore_all(&a.prefs.shortcuts);
    let changed = change.after != a.prefs.shortcuts;
    a.prefs.shortcuts = change.after;
    a.sc.confirm_all = false;
    a.sc.popover = None;
    a.sc.pending_all = changed;
    toast(a, ToastKind::RestoredAll, Some(change.before));
}

pub fn undo_now(a: &mut Ctx) {
    a.sc.pending_all = false;
    let Some(undo) = a.sc.undo.take() else { return };
    a.prefs.shortcuts = undo.before;
    a.sc.popover = None;
    toast(a, ToastKind::Undone, None);
}

pub fn goto(a: &mut Ctx, id: Id) {
    a.sc.popover = None;
    a.sc.capture = None;
    a.sc.confirm_all = false;
    a.sc.retry_id = None;
    a.sc.pending_all = false;
    let filtered = !a.sc.search.trim().is_empty() || a.sc.filter != ScFilter::All;
    if filtered && !visible(a, id) {
        a.sc.saved_filter = Some((std::mem::take(&mut a.sc.search), a.sc.filter));
        a.sc.filter = ScFilter::All;
    }
    a.sc.reveal = Some(id);
    a.sc.highlight = Some((id, Instant::now()));
}

pub fn tick(a: &mut Ctx) -> bool {
    let now = Instant::now();
    let mut busy = false;
    if a.sc.toast.as_ref().is_some_and(|t| now >= t.until) {
        a.sc.toast = None;
        a.sc.undo = None;
    }
    if a.sc.undo.as_ref().is_some_and(|u| now >= u.until) {
        a.sc.undo = None;
    }
    if a.sc
        .highlight
        .is_some_and(|(_, at)| now.duration_since(at) >= Duration::from_millis(1800))
    {
        a.sc.highlight = None;
    }
    if a.sc.toast.is_some() || a.sc.highlight.is_some() || a.sc.capture.is_some() {
        busy = true;
    }
    busy
}

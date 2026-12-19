use super::*;

pub fn start_capture(a: &mut Ctx, id: Id) {
    a.sc.popover = None;
    a.sc.confirm_all = false;
    a.sc.retry_id = None;
    a.sc.pending_all = false;
    a.sc.capture = Some(Capture {
        id,
        keys: crate::platform::keys::Keys::start(),
        mods: sc::Mods::default(),
    });
}

pub fn cancel_capture(a: &mut Ctx) {
    a.sc.capture = None;
    a.sc.pending_all = false;
}

pub fn poll(a: &mut Ctx, ctx: &Context) {
    if ctx.input(|i| i.viewport().focused == Some(false)) {
        cancel_capture(a);
        return;
    }
    let Some(id) = a.sc.capture.as_ref().map(|cap| cap.id) else {
        return;
    };
    if capture_from_events(a, id, ctx) {
        return;
    }
    capture_from_vk(a, ctx);
}

fn capture_from_events(a: &mut Ctx, id: Id, ctx: &Context) -> bool {
    let events: Vec<(
        eframe::egui::Key,
        Option<eframe::egui::Key>,
        eframe::egui::Modifiers,
    )> = ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                } => Some((*key, *physical_key, *modifiers)),
                _ => None,
            })
            .collect()
    });
    for (key, physical, event_mods) in events {
        if key == eframe::egui::Key::Escape {
            cancel_capture(a);
            return true;
        }
        let plain = !event_mods.ctrl && !event_mods.alt && !event_mods.shift;
        if plain
            && matches!(
                key,
                eframe::egui::Key::Backspace | eframe::egui::Key::Delete
            )
        {
            a.sc.capture = None;
            clear_now(a, id);
            return true;
        }
        let key = physical.unwrap_or(key);
        let Some(code) = crate::platform::keys::from_egui(key) else {
            continue;
        };
        let code = crate::platform::keys::numpad_override(key).unwrap_or(code);
        let mut mods = crate::platform::keys::mods_from(&event_mods);
        if crate::platform::keys::mods().contains(sc::WIN) {
            mods.insert(sc::WIN);
        }
        a.sc.capture = None;
        commit(a, id, Binding::new(mods, code));
        return true;
    }
    false
}

fn capture_from_vk(a: &mut Ctx, ctx: &Context) {
    let Some((id, pressed, mods)) = a.sc.capture.as_mut().map(|cap| {
        let pressed = cap.keys.pressed();
        let mods = crate::platform::keys::mods();
        cap.mods = mods;
        (cap.id, pressed, mods)
    }) else {
        return;
    };
    for vk in pressed {
        if sc::is_modifier_vk(vk) {
            continue;
        }
        if vk == 0x1B {
            cancel_capture(a);
            return;
        }
        if (vk == 0x08 || vk == 0x2E) && mods.empty() {
            a.sc.capture = None;
            clear_now(a, id);
            return;
        }
        let Some(code) = sc::from_vk(vk) else {
            continue;
        };
        a.sc.capture = None;
        commit(a, id, Binding::new(mods, code));
        return;
    }
    crate::ui::repaint::after(ctx, Duration::from_millis(16));
}

pub fn commit(a: &mut Ctx, id: Id, binding: Binding) {
    if let Err(problem) = conflict::validate(binding) {
        a.sc.popover = Some(Popover::Problem {
            id,
            staged: Some(binding),
            problem,
        });
        return;
    }
    if let Some(other) = conflict::conflict_with(&a.prefs.shortcuts, id, binding) {
        a.sc.popover = Some(Popover::Conflict {
            id,
            staged: binding,
            other,
            enable: false,
        });
        return;
    }
    if let Some(problem) = conflict::warning(binding) {
        a.sc.popover = Some(Popover::Warn {
            id,
            staged: binding,
            problem,
        });
        return;
    }
    assign_now(a, id, binding);
}

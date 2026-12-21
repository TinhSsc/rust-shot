use crate::core::shortcuts::*;

#[derive(Clone)]
pub struct Change {
    pub before: Shortcuts,
    pub after: Shortcuts,
}

fn change(before: &Shortcuts, after: Shortcuts) -> Change {
    Change {
        before: before.clone(),
        after,
    }
}

pub fn assign(cur: &Shortcuts, id: Id, b: Binding) -> Change {
    let mut after = cur.clone();
    after.set(id, Some(b), Origin::Custom);
    change(cur, after)
}

pub fn prioritize(cur: &Shortcuts, id: Id, b: Binding) -> Change {
    let mut after = cur.clone();
    after.set_override(id, b, Origin::Custom);
    after.get_mut(id).enabled = true;
    change(cur, after)
}

pub fn clear(cur: &Shortcuts, id: Id) -> Change {
    let mut after = cur.clone();
    after.set(id, None, Origin::Custom);
    change(cur, after)
}

pub fn overwrite(cur: &Shortcuts, id: Id, target: Id, b: Binding) -> Change {
    let mut after = cur.clone();
    after.set(target, None, Origin::Custom);
    after.set(id, Some(b), Origin::Custom);
    change(cur, after)
}

pub fn restore(cur: &Shortcuts, id: Id) -> Change {
    let mut after = cur.clone();
    let b = default_text(id).and_then(Binding::parse);
    after.set(
        id,
        b,
        if b.is_some() {
            Origin::Default
        } else {
            Origin::Custom
        },
    );
    change(cur, after)
}

pub fn restore_all(cur: &Shortcuts) -> Change {
    let mut after = cur.clone();
    for id in Id::ALL {
        let b = default_text(id).and_then(Binding::parse);
        let origin = if b.is_some() {
            Origin::Default
        } else {
            Origin::Custom
        };
        after.set(id, b, origin);
    }
    for id in Id::ALL {
        after.get_mut(id).enabled = cur.get(id).enabled;
    }
    change(cur, after)
}

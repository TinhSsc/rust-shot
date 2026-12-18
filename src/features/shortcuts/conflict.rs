#[cfg(test)]
pub use crate::core::shortcuts::problem::{Problem, Reserved};
pub use crate::core::shortcuts::rules::{validate, warning};
use crate::core::shortcuts::*;

pub fn conflict_with(s: &Shortcuts, id: Id, b: Binding) -> Option<Id> {
    let canonical = b.canonical();
    Id::ALL
        .into_iter()
        .find(|other| *other != id && s.get(*other).key.as_deref() == Some(canonical.as_str()))
}

pub fn conflicting(s: &Shortcuts) -> Vec<Id> {
    let mut out = Vec::new();
    for id in Id::ALL {
        if !s.get(id).enabled {
            continue;
        }
        let Some(b) = s.binding(id) else { continue };
        if Id::ALL.into_iter().any(|other| {
            other != id
                && s.get(other).enabled
                && s.get(other).key.as_deref() == Some(b.canonical().as_str())
        }) && !out.contains(&id)
        {
            out.push(id);
        }
    }
    out
}

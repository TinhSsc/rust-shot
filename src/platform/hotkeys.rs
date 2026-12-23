use crate::core::shortcuts::{Id, Shortcuts};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{Error, GlobalHotKeyManager};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Taken(Id),
    Unsupported(Id),
    Other(Id, String),
}

impl Failure {
    pub fn id(&self) -> Id {
        match self {
            Self::Taken(id) | Self::Unsupported(id) | Self::Other(id, _) => *id,
        }
    }
}

pub struct Registry {
    manager: Option<GlobalHotKeyManager>,
    bound: Vec<(Id, HotKey)>,
    errors: [Option<Failure>; crate::core::shortcuts::COUNT],
}

impl Registry {
    pub fn new() -> Result<Self, Error> {
        if crate::core::qa::active() {
            return Ok(Self::disabled());
        }
        Ok(Self {
            manager: Some(GlobalHotKeyManager::new()?),
            bound: Vec::new(),
            errors: Default::default(),
        })
    }

    pub fn disabled() -> Self {
        Self {
            manager: None,
            bound: Vec::new(),
            errors: Default::default(),
        }
    }

    pub fn available(&self) -> bool {
        self.manager.is_some()
    }

    pub fn errors(&self) -> [Option<Failure>; crate::core::shortcuts::COUNT] {
        self.errors.clone()
    }

    pub fn action(&self, hotkey_id: u32) -> Option<Id> {
        self.bound
            .iter()
            .find(|(_, hotkey)| hotkey.id() == hotkey_id)
            .map(|(id, _)| *id)
    }

    fn wanted(set: &Shortcuts) -> Vec<(Id, HotKey)> {
        let mut out: Vec<(Id, HotKey)> = Vec::new();
        for id in Id::ALL {
            let item = set.get(id);
            if !item.enabled || item.override_windows {
                continue;
            }
            let Some(hotkey) = set.binding(id).map(|b| b.hotkey()) else {
                continue;
            };
            if out.iter().any(|(_, taken)| *taken == hotkey) {
                continue;
            }
            out.push((id, hotkey));
        }
        out
    }

    fn to_register(bound: &[(Id, HotKey)], want: &[(Id, HotKey)]) -> Vec<(Id, HotKey)> {
        want.iter()
            .filter(|(_, hotkey)| !bound.iter().any(|(_, held)| held == hotkey))
            .copied()
            .collect()
    }

    fn stale(bound: &[(Id, HotKey)], want: &[(Id, HotKey)]) -> Vec<HotKey> {
        bound
            .iter()
            .filter(|(_, hotkey)| !want.iter().any(|(_, wanted)| wanted == hotkey))
            .map(|(_, hotkey)| *hotkey)
            .collect()
    }

    fn failure(id: Id, error: Error) -> Failure {
        match error {
            Error::AlreadyRegistered(_) => Failure::Taken(id),
            Error::FailedToRegister(_) => Failure::Unsupported(id),
            other => Failure::Other(id, other.to_string()),
        }
    }

    fn log(&self, set: &Shortcuts) {
        let mut parts = Vec::new();
        for id in Id::ALL {
            let item = set.get(id);
            let Some(binding) = set.binding(id) else {
                continue;
            };
            let state = if !item.enabled {
                "off"
            } else if item.override_windows {
                "priority"
            } else if self.errors[id.index()].is_some() {
                "error"
            } else if self.bound.iter().any(|(bound, _)| *bound == id) {
                "registered"
            } else {
                "unregistered"
            };
            parts.push(format!("{}={}:{}", id.key(), binding.canonical(), state));
        }
        let line = if parts.is_empty() {
            "none".to_owned()
        } else {
            parts.join(" ")
        };
        crate::logging::event("HOTKEY", &line);
    }

    pub fn sync(&mut self, set: &Shortcuts) {
        // Priority bindings use the keyboard hook, so they must stay active
        // even when RegisterHotKey itself is unavailable.
        crate::platform::hotkey_override::set_overrides(set.overrides());
        let Some(manager) = self.manager.as_ref() else {
            self.bound.clear();
            self.errors = Default::default();
            return;
        };
        let want = Self::wanted(set);
        self.errors = Default::default();
        for hotkey in Self::stale(&self.bound, &want) {
            let _ = manager.unregister(hotkey);
        }
        self.bound
            .retain(|(_, hotkey)| want.iter().any(|(_, wanted)| wanted == hotkey));
        for (id, hotkey) in &mut self.bound {
            if let Some((new_id, _)) = want.iter().find(|(_, wanted)| *wanted == *hotkey) {
                *id = *new_id;
            }
        }
        for (id, hotkey) in Self::to_register(&self.bound, &want) {
            match manager.register(hotkey) {
                Ok(()) => self.bound.push((id, hotkey)),
                Err(error) => {
                    let failure = Self::failure(id, error);
                    crate::logging::event(
                        "HOTKEY",
                        &format!("register failed id={} reason={:?}", id.key(), failure),
                    );
                    self.errors[id.index()] = Some(failure);
                }
            }
        }
        self.log(set);
    }

    /// Registers the new keys before releasing the old ones, so a failed change
    /// leaves the currently working shortcuts untouched.
    pub fn apply(&mut self, _before: &Shortcuts, after: &Shortcuts) -> Result<(), Failure> {
        let Some(manager) = self.manager.as_ref() else {
            crate::platform::hotkey_override::set_overrides(after.overrides());
            return Ok(());
        };
        let want = Self::wanted(after);
        let mut added: Vec<HotKey> = Vec::new();
        for (id, hotkey) in Self::to_register(&self.bound, &want) {
            match manager.register(hotkey) {
                Ok(()) => added.push(hotkey),
                Err(error) => {
                    for held in added {
                        let _ = manager.unregister(held);
                    }
                    let failure = Self::failure(id, error);
                    crate::logging::event(
                        "HOTKEY",
                        &format!("apply failed id={} reason={:?}", id.key(), failure),
                    );
                    return Err(failure);
                }
            }
        }
        for hotkey in Self::stale(&self.bound, &want) {
            let _ = manager.unregister(hotkey);
        }
        self.bound = want;
        crate::platform::hotkey_override::set_overrides(after.overrides());
        self.errors = Default::default();
        self.log(after);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shortcuts::{Binding, Origin};

    fn hk(text: &str) -> HotKey {
        Binding::parse(text).unwrap().hotkey()
    }

    #[test]
    fn disabled_registry_never_registers_hotkeys() {
        let mut registry = Registry::disabled();
        let before = Shortcuts::default();
        let after = Shortcuts::default();
        registry.sync(&before);
        assert!(registry.errors().iter().all(Option::is_none));
        assert!(registry.action(0).is_none());
        assert!(registry.apply(&before, &after).is_ok());
    }

    #[test]
    fn wanted_skips_disabled_priority_and_duplicate_keys() {
        let mut set = Shortcuts::default();
        assert_eq!(Registry::wanted(&set).len(), 4);
        set.get_mut(Id::Record).enabled = false;
        assert_eq!(Registry::wanted(&set).len(), 3);
        set.get_mut(Id::Pause).override_windows = true;
        assert_eq!(Registry::wanted(&set).len(), 2);
        let dup = Binding::parse("ctrl+shift+s").unwrap();
        set.set(Id::Stop, Some(dup), Origin::Custom);
        assert_eq!(
            Registry::wanted(&set)
                .iter()
                .filter(|(_, hotkey)| *hotkey == dup.hotkey())
                .count(),
            1
        );
    }

    #[test]
    fn to_register_skips_keys_already_held_even_under_another_id() {
        let bound = vec![(Id::Shot, hk("ctrl+shift+s"))];
        let want = vec![
            (Id::Record, hk("ctrl+shift+s")),
            (Id::Pause, hk("ctrl+shift+p")),
        ];
        let ids: Vec<Id> = Registry::to_register(&bound, &want)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids, vec![Id::Pause]);
    }

    #[test]
    fn stale_never_releases_a_wanted_key() {
        let bound = vec![
            (Id::Shot, hk("ctrl+shift+s")),
            (Id::Record, hk("ctrl+shift+r")),
        ];
        let want = vec![(Id::Record, hk("ctrl+shift+r"))];
        let released: Vec<u32> = Registry::stale(&bound, &want)
            .into_iter()
            .map(|hotkey| hotkey.id())
            .collect();
        assert_eq!(released, vec![hk("ctrl+shift+s").id()]);
    }
}

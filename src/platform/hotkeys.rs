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
        Id::ALL
            .into_iter()
            .filter(|id| {
                let item = set.get(*id);
                item.enabled && !item.override_windows
            })
            .filter_map(|id| set.binding(id).map(|b| (id, b.hotkey())))
            .collect()
    }

    pub fn sync(&mut self, set: &Shortcuts) {
        if self.manager.is_none() {
            self.bound.clear();
            self.errors = Default::default();
            return;
        }
        let manager = self.manager.as_ref().expect("checked above");
        crate::platform::hotkey_override::set_overrides(set.overrides());
        let want = Self::wanted(set);
        self.errors = Default::default();
        let old = std::mem::take(&mut self.bound);
        for (id, hotkey) in old {
            if want
                .iter()
                .any(|(want_id, want_key)| want_id == &id && want_key == &hotkey)
            {
                self.bound.push((id, hotkey));
            } else {
                let _ = manager.unregister(hotkey);
            }
        }
        for (id, hotkey) in want {
            if self
                .bound
                .iter()
                .any(|(bound_id, bound_key)| *bound_id == id && *bound_key == hotkey)
            {
                continue;
            }
            match manager.register(hotkey) {
                Ok(()) => self.bound.push((id, hotkey)),
                Err(error) => {
                    self.errors[id.index()] = Some(match error {
                        Error::AlreadyRegistered(_) => Failure::Taken(id),
                        Error::FailedToRegister(_) => Failure::Unsupported(id),
                        other => Failure::Other(id, other.to_string()),
                    });
                }
            }
        }
    }

    fn restore(&mut self, snapshot: &[(Id, HotKey)]) {
        let Some(manager) = self.manager.as_ref() else {
            self.bound.clear();
            return;
        };
        let old = std::mem::take(&mut self.bound);
        for (_, hotkey) in old {
            let _ = manager.unregister(hotkey);
        }
        for (id, hotkey) in snapshot {
            if manager.register(*hotkey).is_ok() {
                self.bound.push((*id, *hotkey));
            }
        }
    }

    pub fn apply(&mut self, before: &Shortcuts, after: &Shortcuts) -> Result<(), Failure> {
        if self.manager.is_none() {
            return Ok(());
        }
        let snapshot = self.bound.clone();
        self.sync(after);
        if let Some(failure) = self.errors.iter().flatten().next().cloned() {
            self.restore(&snapshot);
            self.sync(before);
            return Err(failure);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

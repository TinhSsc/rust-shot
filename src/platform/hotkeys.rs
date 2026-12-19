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
    manager: GlobalHotKeyManager,
    bound: Vec<(Id, HotKey)>,
    errors: [Option<Failure>; crate::core::shortcuts::COUNT],
}

impl Registry {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            manager: GlobalHotKeyManager::new()?,
            bound: Vec::new(),
            errors: Default::default(),
        })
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
            .filter(|id| set.get(*id).enabled)
            .filter_map(|id| set.binding(id).map(|b| (id, b.hotkey())))
            .collect()
    }

    pub fn sync(&mut self, set: &Shortcuts) {
        let want = Self::wanted(set);
        self.errors = Default::default();
        self.bound.retain(|(id, hotkey)| {
            if want
                .iter()
                .any(|(want_id, want_key)| want_id == id && want_key == hotkey)
            {
                true
            } else {
                let _ = self.manager.unregister(*hotkey);
                false
            }
        });
        for (id, hotkey) in want {
            if self
                .bound
                .iter()
                .any(|(bound_id, bound_key)| *bound_id == id && *bound_key == hotkey)
            {
                continue;
            }
            match self.manager.register(hotkey) {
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
        for (_, hotkey) in self.bound.drain(..) {
            let _ = self.manager.unregister(hotkey);
        }
        for (id, hotkey) in snapshot {
            if self.manager.register(*hotkey).is_ok() {
                self.bound.push((*id, *hotkey));
            }
        }
    }

    pub fn apply(&mut self, before: &Shortcuts, after: &Shortcuts) -> Result<(), Failure> {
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

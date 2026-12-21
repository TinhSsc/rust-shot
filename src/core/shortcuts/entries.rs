use super::problem::Reserved;
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcut {
    pub id: Id,
    pub key: Option<String>,
    pub enabled: bool,
    pub scope: Scope,
    pub origin: Origin,
    #[serde(default)]
    pub override_windows: bool,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            id: Id::Shot,
            key: None,
            enabled: true,
            scope: Scope::Global,
            origin: Origin::Custom,
            override_windows: false,
        }
    }
}

impl Shortcut {
    pub fn binding(&self) -> Option<Binding> {
        self.key.as_deref().and_then(Binding::parse)
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    pub version: u8,
    pub items: Vec<Shortcut>,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            version: VERSION,
            items: Id::ALL
                .into_iter()
                .map(|id| Shortcut {
                    id,
                    key: default_text(id).map(str::to_owned),
                    enabled: true,
                    scope: Scope::Global,
                    origin: Origin::Default,
                    override_windows: false,
                })
                .collect(),
        }
    }
}

impl Shortcuts {
    pub fn normalize(&mut self) {
        self.version = VERSION;
        let mut out = Vec::with_capacity(Id::ALL.len());
        for id in Id::ALL {
            let mut item = self
                .items
                .iter()
                .rev()
                .find(|s| s.id == id)
                .cloned()
                .unwrap_or(Shortcut {
                    id,
                    key: default_text(id).map(str::to_owned),
                    enabled: true,
                    scope: Scope::Global,
                    origin: Origin::Default,
                    override_windows: false,
                });
            item.id = id;
            item.scope = Scope::Global;
            let keep_override = item.override_windows;
            item.key = item
                .key
                .as_deref()
                .and_then(Binding::parse)
                .filter(|binding| {
                    rules::validate(*binding).is_ok()
                        || (keep_override
                            && rules::reserved(*binding).is_some_and(Reserved::overridable))
                })
                .map(Binding::canonical);
            item.override_windows = keep_override
                && item
                    .key
                    .as_deref()
                    .and_then(Binding::parse)
                    .and_then(rules::reserved)
                    .is_some_and(Reserved::overridable);
            if item.key.as_deref() != default_text(id) {
                item.origin = Origin::Custom;
            }
            out.push(item);
        }
        for i in 0..out.len() {
            for j in (i + 1)..out.len() {
                if out[i].key.is_some() && out[i].key == out[j].key {
                    out[j].key = None;
                    out[j].origin = Origin::Custom;
                }
            }
        }
        self.items = out;
    }

    pub fn get(&self, id: Id) -> &Shortcut {
        self.items
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| unreachable!("normalize() guarantees every id"))
    }

    pub fn get_mut(&mut self, id: Id) -> &mut Shortcut {
        let index = self
            .items
            .iter()
            .position(|s| s.id == id)
            .unwrap_or_else(|| unreachable!("normalize() guarantees every id"));
        &mut self.items[index]
    }

    pub fn binding(&self, id: Id) -> Option<Binding> {
        self.get(id).binding()
    }

    pub fn set(&mut self, id: Id, binding: Option<Binding>, origin: Origin) {
        let item = self.get_mut(id);
        item.key = binding.map(Binding::canonical);
        item.origin = origin;
        item.override_windows = false;
    }

    pub fn set_override(&mut self, id: Id, binding: Binding, origin: Origin) {
        let item = self.get_mut(id);
        item.key = Some(binding.canonical());
        item.origin = origin;
        item.override_windows = true;
    }

    pub fn overrides(&self) -> Vec<(Id, Binding)> {
        Id::ALL
            .into_iter()
            .filter(|id| {
                let item = self.get(*id);
                item.enabled && item.override_windows
            })
            .filter_map(|id| self.binding(id).map(|b| (id, b)))
            .collect()
    }

    pub fn is_default(&self, id: Id) -> bool {
        self.get(id).key.as_deref() == default_text(id)
    }

    pub fn legacy(&self) -> ([String; 4], [bool; 4]) {
        let mut keys: [String; 4] = Default::default();
        let mut enabled = [false; 4];
        for id in Id::ALL {
            if let Some(i) = id.legacy_index() {
                keys[i] = self.get(id).key.clone().unwrap_or_default();
                enabled[i] = self.get(id).enabled;
            }
        }
        (keys, enabled)
    }
}

pub fn default_text(id: Id) -> Option<&'static str> {
    match id {
        Id::Shot => Some("ctrl+shift+s"),
        Id::Record => Some("ctrl+shift+r"),
        Id::Pause => Some("ctrl+shift+p"),
        Id::Show => Some("ctrl+shift+space"),
        Id::Stop | Id::AddSession | Id::ToggleShow | Id::Collapse | Id::Expand => None,
    }
}

pub fn from_legacy(keys: &[String; 4], enabled: &[bool; 4]) -> Shortcuts {
    let mut out = Shortcuts::default();
    for id in Id::ALL {
        let Some(i) = id.legacy_index() else {
            out.set(id, None, Origin::Custom);
            continue;
        };
        let parsed = Binding::parse(&keys[i]);
        let canonical = parsed.map(Binding::canonical);
        let origin = if canonical.as_deref() == default_text(id) {
            Origin::Default
        } else {
            Origin::Custom
        };
        let item = out.get_mut(id);
        item.key = canonical;
        item.enabled = enabled[i];
        item.origin = origin;
    }
    out
}

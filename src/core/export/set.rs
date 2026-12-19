use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportSet {
    pub template: String,
    pub mode: RunMode,
    pub outputs: Vec<OutputDraft>,
}
impl Default for ExportSet {
    fn default() -> Self {
        Self {
            template: String::new(),
            mode: RunMode::Auto,
            outputs: vec![OutputDraft {
                id: "main".into(),
                name: "Video".into(),
                ..Default::default()
            }],
        }
    }
}
impl ExportSet {
    pub fn enabled(&self) -> impl Iterator<Item = &OutputDraft> {
        self.outputs.iter().filter(|o| o.enabled)
    }
    pub fn enabled_count(&self) -> usize {
        self.enabled().count()
    }
    pub fn migrate(&mut self) {
        for output in &mut self.outputs {
            output.migrate();
            output.sanitize();
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserTemplate {
    pub name: String,
    pub set: ExportSet,
}

fn duplicate_suffix(vi: bool) -> &'static str {
    if vi {
        "bản sao"
    } else {
        "copy"
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProbeCache {
    pub nvenc: bool,
    pub qsv: bool,
    pub mf: bool,
    pub vp9: bool,
    pub checked: bool,
    pub fingerprint: String,
}
impl Default for ProbeCache {
    fn default() -> Self {
        Self {
            nvenc: false,
            qsv: false,
            mf: false,
            vp9: true,
            checked: false,
            fingerprint: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportConfig {
    pub version: u16,
    pub applied: Option<ExportSet>,
    pub draft: ExportSet,
    pub templates: Vec<UserTemplate>,
    pub default_template: String,
    pub probe: ProbeCache,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            version: VERSION,
            applied: None,
            draft: ExportSet::default(),
            templates: Vec::new(),
            default_template: String::new(),
            probe: ProbeCache::default(),
            extra: Default::default(),
        }
    }
}
#[allow(dead_code)]
impl ExportConfig {
    pub fn applied_outputs(&self) -> usize {
        self.applied.as_ref().map_or(1, |s| s.enabled_count())
    }
    pub fn apply(&mut self) -> Vec<validate::Issue> {
        self.draft.migrate();
        let issues = validate::validate(&self.draft);
        if issues.is_empty() {
            self.applied = Some(self.draft.clone());
        }
        issues
    }
    pub fn discard(&mut self) {
        if let Some(applied) = &self.applied {
            self.draft = applied.clone();
        }
    }
    pub fn template_names(&self) -> Vec<String> {
        self.templates.iter().map(|t| t.name.clone()).collect()
    }
    pub fn template_exists(&self, name: &str) -> bool {
        self.templates.iter().any(|t| t.name == name.trim())
    }
    pub fn save_template(&mut self, name: &str) {
        self.save_template_set(name, self.draft.clone());
    }
    pub fn save_template_set(&mut self, name: &str, mut set: ExportSet) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        set.template = name.to_owned();
        if let Some(existing) = self.templates.iter_mut().find(|t| t.name == name) {
            existing.set = set;
        } else {
            self.templates.push(UserTemplate {
                name: name.to_owned(),
                set,
            });
        }
    }
    pub fn rename_template(&mut self, old: &str, new: &str) -> bool {
        let new = new.trim();
        if new.is_empty() || old == new || self.template_exists(new) {
            return false;
        }
        let Some(t) = self.templates.iter_mut().find(|t| t.name == old) else {
            return false;
        };
        t.name = new.to_owned();
        t.set.template = new.to_owned();
        if self.default_template == old {
            self.default_template = new.to_owned();
        }
        true
    }
    pub fn duplicate_template(&mut self, name: &str) -> Option<String> {
        self.duplicate_template_lang(name, true)
    }
    pub fn duplicate_template_lang(&mut self, name: &str, vi: bool) -> Option<String> {
        let t = self.templates.iter().find(|t| t.name == name)?.clone();
        let mut candidate = format!("{name} ({})", duplicate_suffix(vi));
        let mut n = 2;
        while self.template_exists(&candidate) {
            candidate = format!("{name} ({n})");
            n += 1;
        }
        let mut copy = t.set;
        copy.template = candidate.clone();
        self.templates.push(UserTemplate {
            name: candidate.clone(),
            set: copy,
        });
        Some(candidate)
    }
    pub fn delete_template(&mut self, name: &str) {
        self.templates.retain(|t| t.name != name);
        if self.default_template == name {
            self.default_template.clear();
        }
    }
    pub fn apply_default_template(&mut self) {
        self.apply_default_template_lang(true);
    }
    pub fn apply_default_template_lang(&mut self, vi: bool) {
        if self.applied.is_some() || self.default_template.is_empty() {
            return;
        }
        let name = self.default_template.clone();
        if let Some(t) = self.templates.iter().find(|t| t.name == name) {
            self.draft = t.set.clone();
            return;
        }
        if let Some(set) = crate::core::export::catalog::template_by_name(&name) {
            self.draft = crate::core::export::catalog::localize_template(&set, vi);
        }
    }
    pub fn invalidate_probe(&mut self) {
        self.probe.checked = false;
        self.probe.fingerprint.clear();
    }
}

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
            mode: RunMode::Simultaneous,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProbeCache {
    pub nvenc: bool,
    pub qsv: bool,
    pub mf: bool,
    pub vp9: bool,
    pub checked: bool,
}
impl Default for ProbeCache {
    fn default() -> Self {
        Self {
            nvenc: false,
            qsv: false,
            mf: false,
            vp9: true,
            checked: false,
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
        }
    }
}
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
    pub fn save_template(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let mut set = self.draft.clone();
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
    pub fn delete_template(&mut self, name: &str) {
        self.templates.retain(|t| t.name != name);
        if self.default_template == name {
            self.default_template.clear();
        }
    }
}

use crate::core::export::{ResolvedPlan, RunMode};
use crate::settings::preferences::KeepSource;
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MANIFEST_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputEntry {
    pub output_id: String,
    pub final_path: PathBuf,
    pub temp_path: PathBuf,
    pub state: String,
    pub error: Option<String>,
}

impl Default for OutputEntry {
    fn default() -> Self {
        Self {
            output_id: String::new(),
            final_path: PathBuf::new(),
            temp_path: PathBuf::new(),
            state: "pending".into(),
            error: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub version: u32,
    pub session_id: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub mode: RunMode,
    pub capture_fps: u32,
    pub source: Option<crate::Region>,
    pub source_path: PathBuf,
    pub outputs: Vec<OutputEntry>,
    pub resolved_at: Option<u64>,
    pub discarded: bool,
}
impl Default for Manifest {
    fn default() -> Self {
        Self {
            version: MANIFEST_VERSION,
            session_id: String::new(),
            created_at: 0,
            updated_at: 0,
            mode: RunMode::Auto,
            capture_fps: 30,
            source: None,
            source_path: PathBuf::new(),
            outputs: Vec::new(),
            resolved_at: None,
            discarded: false,
        }
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sessions_root() -> PathBuf {
    crate::settings::preferences::config()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("sessions")
}

pub fn session_dir(session: &str) -> PathBuf {
    sessions_root().join(session.replace(['\\', '/', ':'], "-"))
}

pub fn manifest_path(session: &str) -> PathBuf {
    session_dir(session).join("manifest.json")
}

impl Manifest {
    pub fn from_plan(plan: &ResolvedPlan) -> Self {
        let now = now_secs();
        let dir = session_dir(&plan.session_id);
        Self {
            version: MANIFEST_VERSION,
            session_id: plan.session_id.clone(),
            created_at: now,
            updated_at: now,
            mode: plan.mode,
            capture_fps: plan.capture_fps,
            source: Some(plan.source),
            source_path: dir.join("source.mp4"),
            outputs: plan
                .outputs
                .iter()
                .map(|o| OutputEntry {
                    output_id: o.output_id.clone(),
                    final_path: o.final_path.clone(),
                    temp_path: o.temp.clone(),
                    state: "pending".into(),
                    error: None,
                })
                .collect(),
            resolved_at: None,
            discarded: false,
        }
    }
    pub fn save(&mut self) -> Result<(), String> {
        self.updated_at = now_secs();
        let dir = session_dir(&self.session_id);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("manifest.json");
        let tmp = dir.join("manifest.json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(&bytes).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
    pub fn load(session: &str) -> Option<Self> {
        let bytes = std::fs::read(manifest_path(session)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
    pub fn set_output(
        &mut self,
        id: &str,
        state: &str,
        path: Option<&Path>,
        error: Option<String>,
    ) {
        if let Some(entry) = self.outputs.iter_mut().find(|o| o.output_id == id) {
            entry.state = state.to_owned();
            if let Some(path) = path {
                entry.final_path = path.to_path_buf();
            }
            entry.error = error;
        }
        let _ = self.save();
    }
    pub fn all_settled(&self) -> bool {
        !self.outputs.is_empty()
            && self
                .outputs
                .iter()
                .all(|o| matches!(o.state.as_str(), "saved" | "discarded"))
    }
    pub fn mark_settled(&mut self, now: u64) {
        if self.all_settled() && self.resolved_at.is_none() {
            self.resolved_at = Some(now);
            let _ = self.save();
        }
    }
    pub fn keep_expired(&self, keep: KeepSource, now: u64) -> bool {
        if !self.all_settled() {
            return false;
        }
        let resolved = self.resolved_at.unwrap_or(self.updated_at);
        match keep {
            KeepSource::Off => true,
            KeepSource::Day1 => now >= resolved.saturating_add(86_400),
            KeepSource::Day7 => now >= resolved.saturating_add(7 * 86_400),
            KeepSource::Day30 => now >= resolved.saturating_add(30 * 86_400),
            KeepSource::Manual => false,
        }
    }
    pub fn cleanup_source(&mut self, keep: KeepSource, now: u64) -> bool {
        if !self.keep_expired(keep, now) {
            return false;
        }
        if self.source_path.is_file() {
            let _ = std::fs::remove_file(&self.source_path);
        }
        self.discarded = true;
        let _ = self.save();
        true
    }
    pub fn pending_scan() -> Vec<Self> {
        let mut found = Vec::new();
        let Ok(entries) = std::fs::read_dir(sessions_root()) else {
            return found;
        };
        for entry in entries.flatten() {
            let path = entry.path().join("manifest.json");
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(m) = serde_json::from_slice::<Self>(&bytes) {
                    if !m.all_settled() || m.source_path.is_file() || !m.discarded {
                        found.push(m);
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_session(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-manifest-{tag}-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn manifest_roundtrip_and_settle_policy() {
        let _env = crate::core::export::env_lock();
        let dir = temp_session("rt");
        let _cfg = crate::core::export::set_config_dir(&dir);
        let mut m = Manifest {
            session_id: "sess".into(),
            created_at: 100,
            updated_at: 100,
            source_path: dir.join("source.mp4"),
            outputs: vec![
                OutputEntry {
                    output_id: "a".into(),
                    final_path: dir.join("a.mp4"),
                    temp_path: dir.join("a.part"),
                    state: "pending".into(),
                    error: None,
                },
                OutputEntry {
                    output_id: "b".into(),
                    final_path: dir.join("b.mp4"),
                    temp_path: dir.join("b.part"),
                    state: "failed".into(),
                    error: Some("busy".into()),
                },
            ],
            ..Default::default()
        };
        m.save().unwrap();
        let back = Manifest::load("sess").unwrap();
        assert_eq!(back.outputs.len(), 2);
        assert!(!back.all_settled());
        assert!(!back.keep_expired(KeepSource::Off, 1000));
        m.set_output("a", "saved", None, None);
        assert!(!m.all_settled());
        assert!(!m.cleanup_source(KeepSource::Off, 1000));
        m.set_output("b", "saved", None, None);
        m.mark_settled(500);
        assert!(m.keep_expired(KeepSource::Off, 500));
        assert!(!m.keep_expired(KeepSource::Day1, 500 + 86_399));
        assert!(m.keep_expired(KeepSource::Day1, 500 + 86_400));
        assert!(!m.keep_expired(KeepSource::Manual, 10_000_000));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleanup_removes_source_not_outputs() {
        let _env = crate::core::export::env_lock();
        let dir = temp_session("clean");
        let _cfg = crate::core::export::set_config_dir(&dir);
        let source = session_dir("s2").join("source.mp4");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, b"src").unwrap();
        let output = dir.join("out.mp4");
        std::fs::write(&output, b"out").unwrap();
        let mut m = Manifest {
            session_id: "s2".into(),
            created_at: 1,
            source_path: source.clone(),
            outputs: vec![OutputEntry {
                output_id: "a".into(),
                final_path: output.clone(),
                state: "saved".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        m.mark_settled(10);
        assert!(m.cleanup_source(KeepSource::Off, 10));
        assert!(!source.exists());
        assert!(output.is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

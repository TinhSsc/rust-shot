use crate::{i18n::Language, Mode, Region};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
};

mod labels;
mod migrate;
mod types;
use migrate::migrate_loaded;
pub use migrate::remap_legacy_settings_page;

pub use types::*;

pub const SCHEMA_VERSION: u32 = 2;
pub use crate::core::source::{KeepSource, MergeLayout, SourceMode};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub schema_version: u32,
    pub lang: Language,
    pub reduce_motion: bool,
    pub motion: MotionLevel,
    pub enabled: [bool; 4],
    pub keys: [String; 4],
    pub shortcuts: crate::core::shortcuts::Shortcuts,
    pub shortcuts_tour_done: bool,
    pub last_run_version: LastRunVersion,
    pub auto_fold: bool,
    pub pinned: bool,
    pub remember_position: bool,
    pub remember_area: bool,
    pub remember_mode: bool,
    pub position: Option<(i32, i32)>,
    pub area: Option<Region>,
    pub save_image: bool,
    pub copy: bool,
    pub flash: bool,
    pub effects: Effects,
    pub format: String,
    pub delay: u8,
    pub quality: u8,
    pub cursor_photo: bool,
    pub capture_on_release: bool,
    pub clipboard_protect: bool,
    pub video: super::Settings,
    pub directories: [PathBuf; 2],
    pub prefix: String,
    pub suffix: String,
    pub name_template: String,
    pub temp_dir: Option<PathBuf>,
    pub keep_source: KeepSource,
    pub sources: SourceMode,
    pub merge_layout: MergeLayout,
    pub remember_group: bool,
    pub notices: bool,
    pub preview: bool,
    pub seconds: u8,
    pub notice_bar: bool,
    pub notice_group: bool,
    pub theme: u8,
    pub font: u8,
    pub startup: bool,
    pub icon_visibility: IconVisibility,
    pub on_close: CloseAction,
    pub on_launch: LaunchAction,
    pub mode: Mode,
    pub nav_level: NavLevel,
    pub nav_dock: NavDock,
    pub nav_opacity: u8,
    pub always_on_top: bool,
    pub allow_self_capture: bool,
    pub nav_on_record: NavOnRecord,
    pub nav_wait: u8,
    pub nav_hover_expand: bool,
    pub nav_restore: bool,
    pub nav_pin_expand: bool,
    pub hide_on_select: bool,
    pub expand_on_error: bool,
    pub show_progress: bool,
    pub settings_page: usize,
    pub settings_layout: u8,
    pub sidebar_collapsed: bool,
    pub export: crate::core::export::ExportConfig,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(skip)]
    pub read_only: bool,
    #[serde(skip)]
    pub load_issue: Option<LoadIssue>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            lang: Language::En,
            reduce_motion: false,
            motion: MotionLevel::System,
            enabled: [false; 4],
            keys: ["S", "R", "P", "Space"].map(|k| format!("Ctrl+Shift+{k}")),
            shortcuts: Default::default(),
            shortcuts_tour_done: false,
            last_run_version: Default::default(),
            auto_fold: true,
            pinned: false,
            remember_position: true,
            remember_area: true,
            remember_mode: true,
            position: None,
            area: None,
            save_image: true,
            copy: true,
            flash: true,
            effects: Effects::default(),
            format: "png".into(),
            delay: 0,
            quality: 90,
            cursor_photo: false,
            capture_on_release: true,
            clipboard_protect: true,
            video: Default::default(),
            directories: [Mode::Photo, Mode::Video].map(crate::folder),
            prefix: "rust-shot".into(),
            suffix: String::new(),
            name_template: "{prefix}-{session}-{index}.{ext}".into(),
            temp_dir: None,
            keep_source: KeepSource::Off,
            sources: SourceMode::Auto,
            merge_layout: MergeLayout::Grid,
            remember_group: true,
            notices: true,
            preview: true,
            seconds: 5,
            notice_bar: true,
            notice_group: true,
            theme: crate::core::theme::DEFAULT_THEME,
            font: 0,
            startup: false,
            icon_visibility: IconVisibility::Both,
            on_close: CloseAction::Quit,
            on_launch: LaunchAction::Nothing,
            mode: Mode::Photo,
            nav_level: NavLevel::Full,
            nav_dock: NavDock::Dock,
            nav_opacity: 100,
            always_on_top: true,
            allow_self_capture: false,
            nav_on_record: NavOnRecord::Keep,
            nav_wait: 3,
            nav_hover_expand: false,
            nav_restore: true,
            nav_pin_expand: false,
            hide_on_select: true,
            expand_on_error: false,
            show_progress: true,
            settings_page: 0,
            settings_layout: 2,
            sidebar_collapsed: false,
            export: Default::default(),
            extra: Default::default(),
            read_only: false,
            load_issue: None,
        }
    }
}
pub fn config() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("RUST_SHOT_CONFIG") {
        fs::create_dir_all(&path)?;
        return Ok(path.into());
    }
    static BASE: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    let path = BASE
        .get_or_init(|| BaseDirs::new().map(|dirs| dirs.config_dir().join("rust-shot")))
        .as_ref()
        .ok_or(io::ErrorKind::NotFound)?
        .clone();
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn write_synced(path: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.flush()?;
    file.sync_all()?;
    Ok(())
}

fn valid_json(path: &std::path::Path) -> bool {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|mut f| f.read_to_end(&mut bytes))
        .is_ok()
        && serde_json::from_slice::<serde_json::Value>(&bytes).is_ok()
}

pub fn write(name: &str, value: &impl Serialize) -> io::Result<()> {
    let dir = config()?;
    let bytes = serde_json::to_vec_pretty(value)?;
    let target = dir.join(name);
    if target.is_file() && valid_json(&target) {
        let bak = dir.join(format!("{name}.bak"));
        let tmp_bak = dir.join(format!("{name}.bak.tmp"));
        fs::copy(&target, &tmp_bak)?;
        fs::OpenOptions::new()
            .write(true)
            .open(&tmp_bak)?
            .sync_all()?;
        fs::rename(&tmp_bak, &bak)?;
    }
    let tmp = dir.join(format!("{name}.tmp"));
    write_synced(&tmp, &bytes)?;
    fs::rename(&tmp, &target)?;
    Ok(())
}

fn preserve_corrupt(dir: &std::path::Path, name: &str) {
    let source = dir.join(name);
    if !source.is_file() {
        return;
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f");
    let dest = dir.join(format!("{name}.corrupt-{stamp}"));
    let _ = fs::copy(&source, &dest);
    crate::logging::event(
        "CONFIG",
        &format!("kept corrupt file as {}", dest.display()),
    );
}

fn load_file(dir: &std::path::Path, name: &str) -> io::Result<(Preferences, Option<LoadIssue>)> {
    let bytes = fs::read(dir.join(name))?;
    let raw_json: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "corrupt json")),
    };
    let version = raw_json
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    if version.is_some_and(|v| v > SCHEMA_VERSION) {
        let p = Preferences {
            read_only: true,
            ..Default::default()
        };
        return Ok((p, Some(LoadIssue::NewerVersion(version.unwrap_or(0)))));
    }
    let value: Preferences = serde_json::from_value(raw_json.clone())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok((migrate_loaded(value, &raw_json), None))
}

impl Preferences {
    pub fn load() -> Self {
        migrate::migrate_portable_config();
        let mut p = Self::default();
        let Ok(dir) = config() else {
            return p;
        };
        let name = "preferences.json";
        match load_file(&dir, name) {
            Ok((value, issue)) => {
                p = value;
                p.load_issue = issue;
                p.schema_version = p.schema_version.max(SCHEMA_VERSION);
                return p;
            }
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                preserve_corrupt(&dir, name);
                crate::logging::event("CONFIG", "corrupt preferences, trying backup");
                let _ = fs::remove_file(dir.join(name));
                if let Ok((mut value, issue)) = load_file(&dir, "preferences.json.bak") {
                    value.load_issue = issue.or(Some(LoadIssue::CorruptRecovered));
                    return value;
                }
                p.load_issue = Some(LoadIssue::CorruptReset);
            }
            Err(_) => {
                if let Ok((mut value, issue)) = load_file(&dir, "preferences.json.bak") {
                    value.load_issue = issue.or(Some(LoadIssue::BackupRecovered));
                    return value;
                }
            }
        }
        if let Ok(s) = fs::read_to_string(dir.join("preferences.ini")) {
            for line in s.lines() {
                match line {
                    "language=en" => p.lang = Language::En,
                    "reduce_motion=true" => {
                        p.reduce_motion = true;
                        p.motion = MotionLevel::Reduced;
                    }
                    "shortcuts=true" => p.enabled[..2].fill(true),
                    _ => {}
                }
            }
        }
        p
    }

    pub fn save(&self) -> io::Result<()> {
        if self.read_only {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "settings file belongs to a newer version",
            ));
        }
        let mut out = self.clone();
        out.schema_version = SCHEMA_VERSION;
        out.read_only = false;
        out.load_issue = None;
        let (keys, enabled) = out.shortcuts.legacy();
        out.keys = keys;
        out.enabled = enabled;
        write("preferences.json", &out)
    }
    pub fn reduced_motion(&self) -> bool {
        effective_reduced_motion(
            self.motion,
            self.reduce_motion,
            crate::platform::accessibility::animations_enabled(),
        )
    }
    pub fn path(&self, mode: Mode, id: u64) -> PathBuf {
        let ext = if mode == Mode::Video {
            "mp4"
        } else {
            &self.format
        };
        let session = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let stem = crate::core::export::resolve::file_stem(
            &self.name_template,
            &self.prefix,
            &session,
            &self.suffix,
            0,
            &format!("{id}"),
        );
        let dir = &self.directories[mode as usize];
        unique_path(dir.join(format!("{stem}.{ext}")))
    }
}

#[cfg(test)]
#[path = "preferences/tests.rs"]
mod tests;

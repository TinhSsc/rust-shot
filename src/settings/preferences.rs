use crate::{i18n::Language, Mode, Region};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub lang: Language,
    pub reduce_motion: bool,
    pub enabled: [bool; 4],
    pub keys: [String; 4],
    pub shortcuts: crate::core::shortcuts::Shortcuts,
    pub auto_fold: bool,
    pub pinned: bool,
    pub remember_position: bool,
    pub remember_area: bool,
    pub position: Option<(i32, i32)>,
    pub area: Option<Region>,
    pub save_image: bool,
    pub copy: bool,
    pub flash: bool,
    pub effects: Effects,
    pub format: String,
    pub delay: u8,
    pub video: super::Settings,
    pub directories: [PathBuf; 2],
    pub prefix: String,
    pub notices: bool,
    pub preview: bool,
    pub seconds: u8,
    pub theme: u8,
    pub startup: bool,
    pub mode: Mode,
    pub export: crate::core::export::ExportConfig,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            lang: Language::Vi,
            reduce_motion: false,
            enabled: [false; 4],
            keys: ["S", "R", "P", "Space"].map(|k| format!("Ctrl+Shift+{k}")),
            shortcuts: Default::default(),
            auto_fold: true,
            pinned: false,
            remember_position: true,
            remember_area: true,
            position: None,
            area: None,
            save_image: true,
            copy: true,
            flash: true,
            effects: Effects::default(),
            format: "png".into(),
            delay: 0,
            video: Default::default(),
            directories: [Mode::Photo, Mode::Video].map(crate::folder),
            prefix: "rust-shot".into(),
            notices: true,
            preview: true,
            seconds: 5,
            theme: 0,
            startup: false,
            mode: Mode::Photo,
            export: Default::default(),
        }
    }
}
pub fn config() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("RUST_SHOT_CONFIG") {
        fs::create_dir_all(&path)?;
        return Ok(path.into());
    }
    let path = BaseDirs::new()
        .ok_or(io::ErrorKind::NotFound)?
        .config_dir()
        .join("rust-shot");
    fs::create_dir_all(&path)?;
    Ok(path)
}
pub fn write(name: &str, value: &impl Serialize) -> io::Result<()> {
    let dir = config()?;
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(tmp, dir.join(name))
}
impl Preferences {
    pub fn load() -> Self {
        let mut p = Self::default();
        if let Ok(dir) = config() {
            if let Ok(bytes) = fs::read(dir.join("preferences.json")) {
                if let Ok(v) = serde_json::from_slice::<Self>(&bytes) {
                    let v = match serde_json::from_slice::<serde_json::Value>(&bytes) {
                        Ok(raw_json) => migrate_loaded(v, &raw_json),
                        Err(_) => v,
                    };
                    return v;
                }
            }
            if let Ok(s) = fs::read_to_string(dir.join("preferences.ini")) {
                for line in s.lines() {
                    match line {
                        "language=en" => p.lang = Language::En,
                        "reduce_motion=true" => p.reduce_motion = true,
                        "shortcuts=true" => p.enabled[..2].fill(true),
                        _ => {}
                    }
                }
            }
        }
        p
    }

    pub fn save(&self) -> io::Result<()> {
        let mut out = self.clone();
        let (keys, enabled) = out.shortcuts.legacy();
        out.keys = keys;
        out.enabled = enabled;
        write("preferences.json", &out)
    }
    pub fn tr<'a>(&self, vi: &'a str, en: &'a str) -> &'a str {
        if self.lang == Language::Vi {
            vi
        } else {
            en
        }
    }
    pub fn path(&self, mode: Mode, id: u64) -> PathBuf {
        let ext = if mode == Mode::Video {
            "mp4"
        } else {
            &self.format
        };
        let prefix: String = self
            .prefix
            .chars()
            .filter(|c| c.is_alphanumeric() || "-_ ".contains(*c))
            .take(48)
            .collect();
        self.directories[mode as usize].join(format!(
            "{}_{:}_{:03}_{id}.{ext}",
            prefix,
            chrono::Local::now().format("%Y-%m-%d_%H-%M-%S_%3f"),
            std::process::id()
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    pub volume: u8,
    pub brightness: u8,
    pub mask: bool,
    pub dashes: bool,
    pub snap: bool,
    pub region_flash: bool,
    pub border: bool,
    pub march: bool,
    pub pulse: bool,
    pub count: bool,
    pub nav: bool,
    pub icons: bool,
    pub buttons: bool,
    pub menus: bool,
    pub tips: bool,
    pub toast: bool,
    pub sound: bool,
    pub shutter: bool,
    pub tick: bool,
    pub record: bool,
    pub pause: bool,
    pub success: bool,
    pub error: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            volume: 50,
            brightness: 25,
            mask: true,
            dashes: true,
            snap: false,
            region_flash: true,
            border: true,
            march: true,
            pulse: true,
            count: true,
            nav: true,
            icons: true,
            buttons: true,
            menus: true,
            tips: true,
            toast: true,
            sound: false,
            shutter: false,
            tick: false,
            record: false,
            pause: false,
            success: false,
            error: false,
        }
    }
}

#[cfg(test)]
#[path = "preferences/tests.rs"]
mod tests;

fn migrate_loaded(mut v: Preferences, raw_json: &serde_json::Value) -> Preferences {
    if raw_json.get("effects").is_none() {
        v.effects.region_flash = false;
    }
    v.effects.volume = v.effects.volume.min(100);
    v.effects.brightness = v.effects.brightness.min(100);
    if let Some(b) = raw_json.get("remember").and_then(|x| x.as_bool()) {
        if raw_json.get("remember_position").is_none() {
            v.remember_position = b;
        }
        if raw_json.get("remember_area").is_none() {
            v.remember_area = b;
        }
    }
    if raw_json.get("export").is_none() {
        v.export = crate::core::export::ExportConfig::default();
        v.export.draft = crate::settings::export::migrate::legacy(&v.video, &v.prefix);
    }
    if raw_json.get("shortcuts").is_none() {
        v.shortcuts = crate::core::shortcuts::from_legacy(&v.keys, &v.enabled);
    } else if v.shortcuts.version != crate::core::shortcuts::VERSION {
        crate::logging::event(
            "SHORTCUT",
            &format!("unknown version {}", v.shortcuts.version),
        );
        v.shortcuts = Default::default();
    }
    v.shortcuts.normalize();
    let (keys, enabled) = v.shortcuts.legacy();
    v.keys = keys;
    v.enabled = enabled;
    v.export.version = crate::core::export::VERSION;
    if !matches!(v.video.fps, 30 | 60) {
        v.video.fps = 30
    }
    if !matches!(v.format.as_str(), "png" | "jpg" | "webp") {
        v.format = "png".into()
    }
    v.video.bitrate_kbps = v.video.bitrate_kbps.clamp(1000, 50000);
    v.seconds = v.seconds.clamp(2, 15);
    v
}

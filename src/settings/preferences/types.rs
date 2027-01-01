use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LastRunVersion {
    pub msix: Option<String>,
    pub setup: Option<String>,
    pub portable: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseAction {
    #[default]
    Hide,
    Quit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IconVisibility {
    #[default]
    Both,
    Taskbar,
    Tray,
    None,
}

impl IconVisibility {
    pub fn shows_taskbar(self) -> bool {
        matches!(self, Self::Both | Self::Taskbar)
    }
    pub fn shows_tray(self) -> bool {
        matches!(self, Self::Both | Self::Tray)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LaunchAction {
    #[default]
    Nothing,
    Photo,
    Video,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MotionLevel {
    #[default]
    System,
    Full,
    Reduced,
    Off,
}

impl MotionLevel {
    pub fn all() -> [Self; 4] {
        [Self::System, Self::Full, Self::Reduced, Self::Off]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::settings::preferences::labels::motion_level(self, crate::i18n::Language::from_vi(vi))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NavLevel {
    #[default]
    Full,
    Narrow,
    Folded,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NavDock {
    #[default]
    Dock,
    Taskbar,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NavOnRecord {
    #[default]
    Keep,
    Fold,
    Expand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BorderStyle {
    #[default]
    Dashed,
    Solid,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LoadIssue {
    NewerVersion(u32),
    CorruptRecovered,
    CorruptReset,
    BackupRecovered,
}

impl LoadIssue {
    pub fn text(&self, vi: bool) -> String {
        crate::settings::preferences::labels::load_issue(self, crate::i18n::Language::from_vi(vi))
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
    pub flash_border: bool,
    pub border: bool,
    pub border_style: BorderStyle,
    pub border_motion: bool,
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
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            volume: 50,
            brightness: 70,
            mask: true,
            dashes: true,
            snap: false,
            region_flash: true,
            flash_border: true,
            border: true,
            border_style: BorderStyle::Dashed,
            border_motion: true,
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
            shutter: true,
            tick: false,
            record: true,
            pause: false,
            success: false,
            error: true,
            extra: Default::default(),
        }
    }
}

pub fn effective_reduced_motion(
    motion: MotionLevel,
    reduce_motion: bool,
    animations_enabled: bool,
) -> bool {
    match motion {
        MotionLevel::Off | MotionLevel::Reduced => true,
        MotionLevel::Full => reduce_motion,
        MotionLevel::System => reduce_motion || !animations_enabled,
    }
}

pub fn unique_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let parent = path.parent().map(PathBuf::from).unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    for n in 2..=9999 {
        let name = if ext.is_empty() {
            format!("{stem}-{n}")
        } else {
            format!("{stem}-{n}.{ext}")
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_motion_follows_level_and_system_animation_flag() {
        use MotionLevel::*;
        assert!(effective_reduced_motion(System, false, false));
        assert!(!effective_reduced_motion(System, false, true));
        assert!(effective_reduced_motion(System, true, true));
        assert!(!effective_reduced_motion(Full, false, false));
        assert!(effective_reduced_motion(Full, true, false));
        assert!(effective_reduced_motion(Reduced, false, true));
        assert!(effective_reduced_motion(Off, false, true));
    }
}

use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

const PRESETS_JSON: &str = include_str!("../../../docs/multi-export/presets.json");

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub video_kbps: u32,
    pub audio_kbps: u32,
    #[serde(default)]
    pub basis: String,
}
impl Preset {
    pub fn platform(&self) -> &str {
        self.id.split('.').next().unwrap_or(&self.id)
    }
    pub fn level(&self) -> &str {
        self.id.split_once('.').map_or("", |(_, l)| l)
    }
}

#[derive(Deserialize)]
struct PresetFile {
    presets: Vec<Preset>,
}

pub fn presets() -> &'static [Preset] {
    static ALL: OnceLock<Vec<Preset>> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str::<PresetFile>(PRESETS_JSON)
            .expect("embedded presets.json is valid")
            .presets
    })
}

pub fn preset(id: &str) -> Option<&'static Preset> {
    presets().iter().find(|p| p.id == id)
}

pub fn platform_label(platform: &str, vi: bool) -> &'static str {
    match platform {
        "youtube" => "YouTube",
        "tiktok" => "TikTok",
        "instagram" => "Instagram",
        "facebook" => "Facebook",
        "linkedin" => "LinkedIn",
        "x" => "X",
        "vimeo" => "Vimeo",
        "twitch" => "Twitch",
        _ => {
            if vi {
                "Tuỳ chỉnh"
            } else {
                "Custom"
            }
        }
    }
}

pub fn preset_id(platform: &str, level: &str) -> Option<&'static str> {
    let want = format!("{platform}.{level}");
    if let Some(p) = presets().iter().find(|p| p.id == want) {
        return Some(p.id.as_str());
    }
    presets()
        .iter()
        .find(|p| p.platform() == platform)
        .map(|p| p.id.as_str())
}

#[allow(dead_code)]
pub fn level_label(level: &str, vi: bool) -> &'static str {
    match (level, vi) {
        ("low", true) => "Thấp",
        ("low", false) => "Low",
        ("medium", true) => "Trung bình",
        ("medium", false) => "Medium",
        ("high", true) => "Cao",
        ("high", false) => "High",
        ("very-high", true) => "Rất cao",
        ("very-high", false) => "Very high",
        (_, true) => "Tuỳ chỉnh",
        (_, false) => "Custom",
    }
}

pub fn ratio_label(width: u32, height: u32) -> String {
    let g = gcd(width.max(1), height.max(1));
    let (w, h) = (width.max(1) / g, height.max(1) / g);
    match (w, h) {
        (16, 9) => "16:9".into(),
        (9, 16) => "9:16".into(),
        (1, 1) => "1:1".into(),
        (4, 5) => "4:5".into(),
        (21, 9) => "21:9".into(),
        (4, 3) => "4:3".into(),
        (3, 4) => "3:4".into(),
        (2, 1) => "2:1".into(),
        _ => format!("{w}:{h}"),
    }
}
fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

pub fn draft_from_preset(id: &str, keep_id: &str, suffix: &str, vi: bool) -> Option<OutputDraft> {
    let p = preset(id)?;
    let platform = platform_label(p.platform(), vi);
    Some(OutputDraft {
        id: keep_id.into(),
        name: platform.into(),
        preset: p.id.clone(),
        level: p.level().into(),
        follow_source: false,
        width: p.width,
        height: p.height,
        ratio: ratio_label(p.width, p.height),
        fps: p.fps,
        fps_source: false,
        fit: Fit::Contain,
        anchor: [0.5, 0.5],
        quality: Quality::from_level(p.level()),
        composition: Some(Composition {
            layout: FrameLayout::Contain,
            ..Default::default()
        }),
        encode: EncodeDraft {
            video_kbps: p.video_kbps,
            ..Default::default()
        },
        audio: AudioDraft {
            kbps: p.audio_kbps,
            ..Default::default()
        },
        file: FileDraft {
            suffix: if suffix.is_empty() {
                p.platform().to_owned()
            } else {
                suffix.to_owned()
            },
            ..Default::default()
        },
        ..Default::default()
    })
}

#[path = "templates.rs"]
mod templates;
pub use templates::*;
#[cfg(test)]
mod tests;

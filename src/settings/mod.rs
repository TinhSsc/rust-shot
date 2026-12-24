pub mod export;
pub mod preferences;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub fps: u32,
    pub bitrate_kbps: u32,
    pub show_cursor: bool,
    pub countdown_secs: u8,
    pub minimal: bool,
    pub mic: bool,
    pub system_audio: bool,
    pub quality: String,
    pub multi_source: bool,
    pub mic_device: Option<String>,
    pub system_device: Option<String>,
    pub mic_volume: u8,
    pub system_volume: u8,
    pub split_track: bool,
    #[serde(default)]
    pub intermediate: crate::core::export::Intermediate,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            fps: 30,
            bitrate_kbps: 8000,
            show_cursor: true,
            countdown_secs: 0,
            minimal: false,
            mic: false,
            system_audio: false,
            quality: "standard".into(),
            multi_source: false,
            mic_device: None,
            system_device: None,
            mic_volume: 80,
            system_volume: 80,
            split_track: false,
            intermediate: crate::core::export::Intermediate::Fast,
            extra: Default::default(),
        }
    }
}

pub const AUDIO_BACKEND_AVAILABLE: bool = true;

impl Settings {
    pub fn audio_available() -> bool {
        AUDIO_BACKEND_AVAILABLE
    }
}

#[test]
fn video_defaults() {
    let s = Settings::default();
    assert_eq!((s.fps, s.bitrate_kbps, s.show_cursor), (30, 8000, true));
    assert!(!s.minimal);
    assert!(!s.mic && !s.system_audio);
    assert_eq!(s.quality, "standard");
    assert!(!s.multi_source && !s.split_track);
    assert_eq!((s.mic_volume, s.system_volume), (80, 80));
}

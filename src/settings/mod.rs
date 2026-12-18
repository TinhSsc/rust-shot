pub mod export;
pub mod preferences;
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub fps: u32,
    pub bitrate_kbps: u32,
    pub show_cursor: bool,
    pub countdown_secs: u8,
    pub minimal: bool,
    pub mic: bool,
    pub system_audio: bool,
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
        }
    }
}
#[test]
fn video_defaults() {
    let s = Settings::default();
    assert_eq!((s.fps, s.bitrate_kbps, s.show_cursor), (30, 8000, true));
    assert!(!s.minimal);
    assert!(!s.mic && !s.system_audio);
}

const QUALITY_TABLE: [[[[u32; 4]; 4]; 2]; 5] = [
    [
        [
            [600, 700, 900, 1100],
            [1200, 1400, 1800, 2200],
            [2200, 2600, 3200, 3900],
            [3600, 4200, 5200, 6200],
        ],
        [
            [1000, 1200, 1500, 1800],
            [2000, 2400, 3000, 3600],
            [3600, 4200, 5200, 6200],
            [5600, 6600, 8200, 9600],
        ],
    ],
    [
        [
            [1000, 1200, 1500, 1800],
            [2000, 2400, 3000, 3600],
            [3600, 4200, 5200, 6200],
            [5600, 6600, 8200, 9600],
        ],
        [
            [1600, 1900, 2400, 2900],
            [3200, 3800, 4800, 5700],
            [5800, 6800, 8400, 10000],
            [8800, 10400, 13000, 15200],
        ],
    ],
    [
        [
            [1600, 1900, 2400, 2900],
            [3200, 3800, 4800, 5700],
            [5800, 6800, 8400, 10000],
            [8800, 10400, 13000, 15200],
        ],
        [
            [2600, 3100, 3900, 4700],
            [5200, 6200, 7800, 9300],
            [9400, 11000, 13800, 16200],
            [14400, 17000, 21000, 24800],
        ],
    ],
    [
        [
            [2600, 3100, 3900, 4700],
            [5200, 6200, 7800, 9300],
            [9400, 11000, 13800, 16200],
            [14400, 17000, 21000, 24800],
        ],
        [
            [4400, 5200, 6600, 7900],
            [8800, 10400, 13000, 15200],
            [15800, 18600, 23200, 27400],
            [24200, 28600, 35600, 42000],
        ],
    ],
    [
        [
            [4400, 5200, 6600, 7900],
            [8800, 10400, 13000, 15200],
            [15800, 18600, 23200, 27400],
            [24200, 28600, 35600, 42000],
        ],
        [
            [7200, 8600, 10800, 12900],
            [14400, 17200, 21600, 25800],
            [25800, 30400, 38600, 46000],
            [39600, 46800, 59200, 70400],
        ],
    ],
];

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    Saving,
    #[default]
    Standard,
    High,
    VeryHigh,
    Extreme,
    Lossless,
    Custom,
}
impl Quality {
    pub fn all() -> [Self; 4] {
        [Self::Saving, Self::Standard, Self::High, Self::VeryHigh]
    }
    pub fn all_quick() -> [Self; 6] {
        [
            Self::Saving,
            Self::Standard,
            Self::High,
            Self::VeryHigh,
            Self::Extreme,
            Self::Lossless,
        ]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::quality(self, crate::i18n::Language::from_vi(vi))
    }
    fn tier(self) -> Option<usize> {
        match self {
            Self::Saving => Some(0),
            Self::Standard => Some(1),
            Self::High => Some(2),
            Self::VeryHigh => Some(3),
            Self::Extreme | Self::Lossless | Self::Custom => None,
        }
    }
    pub fn verified_kbps(
        self,
        w: u32,
        h: u32,
        fps: u32,
        codec: Codec,
        encoder: &str,
    ) -> Option<u32> {
        let tier = self.tier()?;
        let pixels = w.max(2) as u64 * h.max(2) as u64;
        let bucket = if pixels <= 854 * 480 {
            0
        } else if pixels <= 1280 * 720 {
            1
        } else if pixels <= 1920 * 1080 {
            2
        } else if pixels <= 2560 * 1440 {
            3
        } else if pixels <= 3840 * 2160 {
            4
        } else {
            return None;
        };
        let fps_bucket = match fps {
            1..=30 => 0,
            31..=60 => 1,
            _ => return None,
        };
        let gpu = encoder != "libx264" && encoder != "libvpx-vp9";
        let combo = match (codec, gpu) {
            (Codec::H264, false) => 0,
            (Codec::H264, true) => 1,
            (Codec::Vp9, false) => 2,
            (Codec::Vp9, true) => 3,
        };
        Some(QUALITY_TABLE[bucket][fps_bucket][tier][combo])
    }
    pub fn kbps(self, w: u32, h: u32, fps: u32) -> u32 {
        if let Some(k) = self.verified_kbps(w, h, fps, Codec::H264, "libx264") {
            return k;
        }
        let bpp = match self {
            Self::Saving => 0.05,
            Self::Standard => 0.08,
            Self::High => 0.13,
            Self::VeryHigh => 0.19,
            Self::Extreme => 0.30,
            Self::Lossless => 0.60,
            Self::Custom => 0.13,
        };
        let raw = w.max(2) as f64 * h.max(2) as f64 * fps.max(1) as f64 * bpp / 1000.;
        let cap = if matches!(self, Self::Extreme | Self::Lossless) {
            200_000.
        } else {
            100_000.
        };
        ((raw / 100.).round() * 100.).clamp(100., cap) as u32
    }
    pub fn crf(self, codec: Codec) -> Option<u8> {
        Some(match (self, codec) {
            (Self::Saving, Codec::H264) => 28,
            (Self::Standard, Codec::H264) => 23,
            (Self::High, Codec::H264) => 20,
            (Self::VeryHigh, Codec::H264) => 18,
            (Self::Extreme, Codec::H264) => 12,
            (Self::Lossless, Codec::H264) => 0,
            (Self::Saving, Codec::Vp9) => 36,
            (Self::Standard, Codec::Vp9) => 32,
            (Self::High, Codec::Vp9) => 28,
            (Self::VeryHigh, Codec::Vp9) => 24,
            (Self::Extreme, Codec::Vp9) => 17,
            (Self::Lossless, Codec::Vp9) => 0,
            (Self::Custom, _) => return None,
        })
    }
    pub fn from_level(level: &str) -> Self {
        match level {
            "low" => Self::Saving,
            "medium" => Self::Standard,
            "high" => Self::High,
            "very-high" => Self::VeryHigh,
            "extreme" => Self::Extreme,
            "lossless" => Self::Lossless,
            _ => Self::Custom,
        }
    }
    pub fn level(self) -> &'static str {
        match self {
            Self::Saving => "low",
            Self::Standard => "medium",
            Self::High => "high",
            Self::VeryHigh => "very-high",
            Self::Extreme => "extreme",
            Self::Lossless => "lossless",
            Self::Custom => "custom",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fit {
    #[default]
    Contain,
    Blur,
    Cover,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Container {
    #[default]
    Mp4,
    Mkv,
    Webm,
}
impl Container {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
        }
    }
    pub fn muxer(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "matroska",
            Self::Webm => "webm",
        }
    }
    pub fn codec(self) -> Codec {
        match self {
            Self::Webm => Codec::Vp9,
            _ => Codec::H264,
        }
    }
    pub fn audio_codec(self) -> &'static str {
        match self {
            Self::Webm => "libopus",
            _ => "aac",
        }
    }
    pub fn supports(self, codec: Codec) -> bool {
        matches!(
            (self, codec),
            (Self::Webm, Codec::Vp9) | (Self::Mp4 | Self::Mkv, Codec::H264)
        )
    }
    pub fn all() -> [Self; 3] {
        [Self::Mp4, Self::Mkv, Self::Webm]
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::Webm => "WebM",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    #[default]
    H264,
    Vp9,
}
impl Codec {
    pub fn name(self) -> &'static str {
        match self {
            Self::H264 => "H.264",
            Self::Vp9 => "VP9",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Encoder {
    #[default]
    Auto,
    Cpu,
    Gpu,
}
impl Encoder {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::encoder(self, crate::i18n::Language::from_vi(vi))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RateControl {
    #[default]
    Vbr,
    Cbr,
    Crf(u8),
}
impl RateControl {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vbr => "VBR",
            Self::Cbr => "CBR",
            Self::Crf(_) => "CRF",
        }
    }
    pub fn crf(self) -> Option<u8> {
        match self {
            Self::Crf(q) => Some(q),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AudioMode {
    Off,
    #[default]
    IfPresent,
    Required,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunMode {
    #[default]
    Auto,
    Simultaneous,
    Deferred,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpeedPreset {
    #[default]
    Auto,
    Ultrafast,
    Superfast,
    Veryfast,
    Faster,
    Fast,
    Medium,
    Slow,
    Slower,
    Veryslow,
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
    P7,
    Realtime,
    Good,
    Best,
}
impl SpeedPreset {
    pub fn cpu_presets() -> [Self; 9] {
        [
            Self::Ultrafast,
            Self::Superfast,
            Self::Veryfast,
            Self::Faster,
            Self::Fast,
            Self::Medium,
            Self::Slow,
            Self::Slower,
            Self::Veryslow,
        ]
    }
    pub fn nvenc_presets() -> [Self; 7] {
        [
            Self::P1,
            Self::P2,
            Self::P3,
            Self::P4,
            Self::P5,
            Self::P6,
            Self::P7,
        ]
    }
    pub fn vp9_presets() -> [Self; 3] {
        [Self::Realtime, Self::Good, Self::Best]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::speed_preset(self, crate::i18n::Language::from_vi(vi))
    }
    fn cpu_slug(self) -> &'static str {
        match self {
            Self::Ultrafast => "ultrafast",
            Self::Superfast => "superfast",
            Self::Veryfast => "veryfast",
            Self::Faster => "faster",
            Self::Fast => "fast",
            Self::Medium => "medium",
            Self::Slow => "slow",
            Self::Slower => "slower",
            Self::Veryslow => "veryslow",
            _ => "veryfast",
        }
    }
    fn nvenc_slug(self) -> &'static str {
        match self {
            Self::P1 => "p1",
            Self::P2 => "p2",
            Self::P3 => "p3",
            Self::P4 => "p4",
            Self::P5 => "p5",
            Self::P6 => "p6",
            Self::P7 => "p7",
            Self::Ultrafast | Self::Superfast | Self::Veryfast => "p2",
            Self::Faster | Self::Fast => "p4",
            Self::Medium => "p5",
            Self::Slow => "p6",
            Self::Slower | Self::Veryslow => "p7",
            _ => "p4",
        }
    }
    /// Args that replace the encoder's default `-preset`/`-deadline` flags.
    pub fn ffmpeg_args(self, encoder: &str, cpu_used: u8) -> Vec<String> {
        match encoder {
            "libx264" => vec!["-preset".into(), self.cpu_slug().into()],
            "h264_nvenc" => vec!["-preset".into(), self.nvenc_slug().into()],
            "h264_qsv" | "h264_mf" => {
                let slug = match self {
                    Self::Veryslow => "veryslow",
                    Self::Slower => "slower",
                    Self::Slow => "slow",
                    Self::Medium => "medium",
                    Self::Fast => "fast",
                    Self::Faster => "faster",
                    _ => "veryfast",
                };
                vec!["-preset".into(), slug.into()]
            }
            "libvpx-vp9" => {
                let deadline = match self {
                    Self::Good => "good",
                    Self::Best => "best",
                    _ => "realtime",
                };
                vec![
                    "-deadline".into(),
                    deadline.into(),
                    "-cpu-used".into(),
                    cpu_used.clamp(0, 8).to_string(),
                ]
            }
            _ => Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tune {
    #[default]
    None,
    Film,
    Animation,
    Grain,
    StillImage,
    FastDecode,
}
impl Tune {
    pub fn all() -> [Self; 6] {
        [
            Self::None,
            Self::Film,
            Self::Animation,
            Self::Grain,
            Self::StillImage,
            Self::FastDecode,
        ]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::tune(self, crate::i18n::Language::from_vi(vi))
    }
    pub fn slug(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Film => Some("film"),
            Self::Animation => Some("animation"),
            Self::Grain => Some("grain"),
            Self::StillImage => Some("stillimage"),
            Self::FastDecode => Some("fastdecode"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PixelFormat {
    #[default]
    Auto,
    Yuv420p,
    Yuv420p10le,
    Yuv444p,
    Yuva420p,
}
impl PixelFormat {
    pub fn all() -> [Self; 5] {
        [
            Self::Auto,
            Self::Yuv420p,
            Self::Yuv420p10le,
            Self::Yuv444p,
            Self::Yuva420p,
        ]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::pixel_format(self, crate::i18n::Language::from_vi(vi))
    }
    /// Effective format; `alpha` forces yuva420p for `Auto`.
    pub fn resolve(self, alpha: bool) -> &'static str {
        match self {
            Self::Auto => {
                if alpha {
                    "yuva420p"
                } else {
                    "yuv420p"
                }
            }
            Self::Yuv420p => "yuv420p",
            Self::Yuv420p10le => "yuv420p10le",
            Self::Yuv444p => "yuv444p",
            Self::Yuva420p => "yuva420p",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    #[default]
    Auto,
    High,
    High444,
    Vp90,
    Vp91,
    Vp92,
    Vp93,
}
impl Profile {
    pub fn h264() -> [Self; 3] {
        [Self::Auto, Self::High, Self::High444]
    }
    pub fn vp9() -> [Self; 5] {
        [Self::Auto, Self::Vp90, Self::Vp91, Self::Vp92, Self::Vp93]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::profile(self, crate::i18n::Language::from_vi(vi))
    }
    pub fn ffmpeg_value(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::High => Some("high"),
            Self::High444 => Some("high444"),
            Self::Vp90 => Some("0"),
            Self::Vp91 => Some("1"),
            Self::Vp92 => Some("2"),
            Self::Vp93 => Some("3"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScaleFilter {
    #[default]
    Bicubic,
    Lanczos,
    Bilinear,
}
impl ScaleFilter {
    pub fn all() -> [Self; 3] {
        [Self::Bicubic, Self::Lanczos, Self::Bilinear]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::scale_filter(self, crate::i18n::Language::from_vi(vi))
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Bicubic => "bicubic",
            Self::Lanczos => "lanczos",
            Self::Bilinear => "bilinear",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Intermediate {
    #[default]
    Fast,
    High,
    Lossless,
}
impl Intermediate {
    pub fn all() -> [Self; 3] {
        [Self::Fast, Self::High, Self::Lossless]
    }
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::intermediate(self, crate::i18n::Language::from_vi(vi))
    }
    pub fn crf(self) -> u8 {
        match self {
            Self::Fast => 16,
            Self::High => 10,
            Self::Lossless => 0,
        }
    }
    pub fn preset(self) -> &'static str {
        match self {
            Self::Fast => "veryfast",
            Self::High => "slow",
            Self::Lossless => "ultrafast",
        }
    }
}

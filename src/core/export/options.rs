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
    Standard,
    #[default]
    High,
    VeryHigh,
    Custom,
}
impl Quality {
    pub fn all() -> [Self; 4] {
        [Self::Saving, Self::Standard, Self::High, Self::VeryHigh]
    }
    pub fn label(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Saving, true) => "Tiết kiệm",
            (Self::Saving, false) => "Saving",
            (Self::Standard, true) => "Tiêu chuẩn",
            (Self::Standard, false) => "Standard",
            (Self::High, true) => "Cao",
            (Self::High, false) => "High",
            (Self::VeryHigh, true) => "Rất cao",
            (Self::VeryHigh, false) => "Very high",
            (Self::Custom, true) => "Tuỳ chỉnh",
            (Self::Custom, false) => "Custom",
        }
    }
    fn tier(self) -> Option<usize> {
        match self {
            Self::Saving => Some(0),
            Self::Standard => Some(1),
            Self::High => Some(2),
            Self::VeryHigh => Some(3),
            Self::Custom => None,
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
            Self::Custom => 0.13,
        };
        let raw = w.max(2) as f64 * h.max(2) as f64 * fps.max(1) as f64 * bpp / 1000.;
        ((raw / 100.).round() * 100.).clamp(100., 100_000.) as u32
    }
    pub fn from_level(level: &str) -> Self {
        match level {
            "low" => Self::Saving,
            "medium" => Self::Standard,
            "high" => Self::High,
            "very-high" => Self::VeryHigh,
            _ => Self::Custom,
        }
    }
    pub fn level(self) -> &'static str {
        match self {
            Self::Saving => "low",
            Self::Standard => "medium",
            Self::High => "high",
            Self::VeryHigh => "very-high",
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
#[allow(dead_code)]
impl Fit {
    pub fn key(self) -> &'static str {
        match self {
            Self::Contain => "contain",
            Self::Blur => "blur",
            Self::Cover => "cover",
        }
    }
    pub fn label(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Contain, true) => "Giữ đủ",
            (Self::Contain, false) => "Contain",
            (Self::Blur, true) => "Nền mờ",
            (Self::Blur, false) => "Blur",
            (Self::Cover, true) => "Cắt đầy",
            (Self::Cover, false) => "Cover",
        }
    }
    pub fn all() -> [Self; 3] {
        [Self::Contain, Self::Blur, Self::Cover]
    }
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
    #[allow(dead_code)]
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
        match (self, vi) {
            (Self::Auto, true) => "Tự động",
            (Self::Auto, false) => "Automatic",
            (Self::Cpu, true) => "CPU (x264)",
            (Self::Cpu, false) => "CPU (x264)",
            (Self::Gpu, true) => "Phần cứng",
            (Self::Gpu, false) => "Hardware",
        }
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
#[allow(dead_code)]
impl RunMode {
    pub fn label(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Auto, true) => "Tự động",
            (Self::Auto, false) => "Automatic",
            (Self::Simultaneous, true) => "Đồng thời",
            (Self::Simultaneous, false) => "Simultaneous",
            (Self::Deferred, true) => "Ghi nguồn rồi xuất",
            (Self::Deferred, false) => "Record source, then export",
        }
    }
}

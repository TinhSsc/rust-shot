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
    fn bpp(self) -> f32 {
        match self {
            Self::Saving => 0.05,
            Self::Standard => 0.08,
            Self::High => 0.13,
            Self::VeryHigh => 0.19,
            Self::Custom => 0.13,
        }
    }
    pub fn kbps(self, w: u32, h: u32, fps: u32) -> u32 {
        let raw = w.max(2) as f64 * h.max(2) as f64 * fps.max(1) as f64 * self.bpp() as f64 / 1000.;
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
    Simultaneous,
    Deferred,
}

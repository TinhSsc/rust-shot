mod encoding;
mod labels;
mod quality;

pub use encoding::*;
pub use quality::Quality;
use serde::{Deserialize, Serialize};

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
    Gif,
}
impl Container {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Gif => "gif",
        }
    }
    pub fn muxer(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "matroska",
            Self::Webm => "webm",
            Self::Gif => "gif",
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
            (Self::Webm, Codec::Vp9) | (Self::Mp4 | Self::Mkv | Self::Gif, Codec::H264)
        )
    }
    pub fn all() -> [Self; 4] {
        [Self::Mp4, Self::Mkv, Self::Webm, Self::Gif]
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::Webm => "WebM",
            Self::Gif => "GIF",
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

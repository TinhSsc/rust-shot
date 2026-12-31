use serde::{Deserialize, Serialize};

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
    pub fn crf(self) -> u8 {
        match self {
            Self::Fast => 16,
            Self::High => 10,
            Self::Lossless => 0,
        }
    }
}

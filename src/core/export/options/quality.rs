use super::Codec;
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

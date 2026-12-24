use super::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EncodeDraft {
    pub container: Container,
    pub codec: Codec,
    pub video_kbps: u32,
    pub rate: RateControl,
    pub gop: u32,
    pub encoder: Encoder,
    #[serde(default)]
    pub preset: SpeedPreset,
    #[serde(default = "default_cpu_used")]
    pub cpu_used: u8,
    #[serde(default)]
    pub tune: Tune,
    #[serde(default)]
    pub pixel_format: PixelFormat,
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub lossless: bool,
}
fn default_cpu_used() -> u8 {
    8
}
impl Default for EncodeDraft {
    fn default() -> Self {
        Self {
            container: Container::Mp4,
            codec: Codec::H264,
            video_kbps: 8000,
            rate: RateControl::Vbr,
            gop: 0,
            encoder: Encoder::Auto,
            preset: SpeedPreset::Auto,
            cpu_used: 8,
            tune: Tune::None,
            pixel_format: PixelFormat::Auto,
            profile: Profile::Auto,
            lossless: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioDraft {
    pub mode: AudioMode,
    pub kbps: u32,
    pub mono: bool,
}
impl Default for AudioDraft {
    fn default() -> Self {
        Self {
            mode: AudioMode::IfPresent,
            kbps: 192,
            mono: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileDraft {
    pub dir: Option<PathBuf>,
    pub prefix: String,
    pub suffix: String,
    pub name: String,
}
impl Default for FileDraft {
    fn default() -> Self {
        Self {
            dir: None,
            prefix: String::new(),
            suffix: String::new(),
            name: "{prefix}-{session}-{index}.{ext}".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputDraft {
    pub id: String,
    pub enabled: bool,
    pub name: String,
    pub preset: String,
    pub level: String,
    pub fit: Fit,
    pub anchor: [f32; 2],
    pub quality: Quality,
    pub composition: Option<Composition>,
    pub follow_source: bool,
    pub width: u32,
    pub height: u32,
    pub ratio: String,
    pub lock_ratio: bool,
    pub fps: u32,
    pub fps_source: bool,
    pub encode: EncodeDraft,
    pub audio: AudioDraft,
    pub file: FileDraft,
}
impl Default for OutputDraft {
    fn default() -> Self {
        Self {
            id: String::new(),
            enabled: true,
            name: String::new(),
            preset: "custom".into(),
            level: "medium".into(),
            fit: Fit::Contain,
            anchor: [0.5, 0.5],
            quality: Quality::Standard,
            composition: None,
            follow_source: true,
            width: 1920,
            height: 1080,
            ratio: "source".into(),
            lock_ratio: true,
            fps: 30,
            fps_source: true,
            encode: EncodeDraft::default(),
            audio: AudioDraft::default(),
            file: FileDraft::default(),
        }
    }
}
impl OutputDraft {
    pub fn comp(&self) -> Composition {
        self.composition.clone().unwrap_or_default()
    }
    pub fn set_comp(&mut self, c: Composition) {
        self.composition = Some(c);
    }
    pub fn migrate(&mut self) {
        if self.composition.is_some() {
            return;
        }
        let layout = if self.fit == Fit::Cover {
            FrameLayout::Fill
        } else {
            FrameLayout::Contain
        };
        let background = if self.fit == Fit::Blur {
            Background::Blur { amount: 12. }
        } else {
            Background::default()
        };
        let ax = self.anchor[0].clamp(0., 1.);
        let ay = self.anchor[1].clamp(0., 1.);
        let (layout, offset) = if (ax - 0.5).abs() > 0.01 || (ay - 0.5).abs() > 0.01 {
            let k = if self.fit == Fit::Cover { 1.0 } else { 0.5 };
            (FrameLayout::Free, [(ax - 0.5) * k, (ay - 0.5) * k])
        } else {
            (layout, [0.0, 0.0])
        };
        let mut c = Composition {
            layout,
            offset,
            zoom: 1.0,
            background,
            snap: true,
            ..Default::default()
        };
        c.sanitize();
        self.composition = Some(c);
    }
    pub fn sanitize(&mut self) {
        if let Some(c) = &mut self.composition {
            c.sanitize();
        }
    }
    pub fn mark_custom(&mut self) {
        self.quality = Quality::Custom;
        self.level = "custom".into();
    }
    pub fn apply_quality(&mut self, q: Quality, size: Option<(u32, u32)>, fps: u32) {
        self.quality = q;
        self.level = q.level().into();
        if q == Quality::Custom {
            return;
        }
        let (w, h) = size.unwrap_or((self.width.max(2), self.height.max(2)));
        let fps = fps.max(1);
        if matches!(q, Quality::Extreme | Quality::Lossless) {
            if let Some(crf) = q.crf(self.encode.codec) {
                self.encode.rate = RateControl::Crf(crf);
            }
            self.encode.lossless = q == Quality::Lossless;
            if self.encode.preset == SpeedPreset::Auto && q == Quality::Extreme {
                self.encode.preset = SpeedPreset::Slow;
            }
            self.encode.video_kbps = q.kbps(w, h, fps);
            return;
        }
        self.encode.lossless = false;
        match self.encode.rate {
            RateControl::Crf(_) => {
                if let Some(crf) = q.crf(self.encode.codec) {
                    self.encode.rate = RateControl::Crf(crf);
                }
            }
            rate => {
                self.encode.rate = rate;
                self.encode.video_kbps = q.kbps(w, h, fps);
            }
        }
    }
    pub fn sample_suffix(&self, index: usize) -> String {
        let base = if self.file.suffix.trim().is_empty() {
            format!("{}{}", self.name.trim(), index + 1)
        } else {
            self.file.suffix.trim().to_owned()
        };
        base
    }
}

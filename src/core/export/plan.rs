use super::*;
use crate::Region;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OutputPlan {
    pub output_id: String,
    pub name: String,
    pub source_w: u32,
    pub source_h: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub video_kbps: u32,
    pub audio_kbps: u32,
    pub audio: bool,
    #[serde(default)]
    pub audio_mono: bool,
    #[serde(default)]
    pub audio_split: bool,
    pub codec: Codec,
    pub container: Container,
    pub encoder: String,
    pub rate: RateControl,
    pub gop: u32,
    pub composition: Composition,
    pub alpha: bool,
    pub graph: String,
    pub bg_inputs: Vec<Vec<String>>,
    pub temp: PathBuf,
    pub final_path: PathBuf,
    #[serde(default)]
    pub sources: Vec<Region>,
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

impl OutputPlan {
    fn pipe_input(&self) -> Vec<String> {
        vec![
            "-f".into(),
            "rawvideo".into(),
            "-pixel_format".into(),
            "bgr0".into(),
            "-video_size".into(),
            format!("{}x{}", self.source_w, self.source_h),
            "-framerate".into(),
            self.fps.to_string(),
            "-i".into(),
            "pipe:0".into(),
        ]
    }

    pub fn ffmpeg_args(&self) -> Vec<String> {
        let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-n"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        a.extend(self.pipe_input());
        for extra in &self.bg_inputs {
            a.extend(extra.clone());
        }
        a.extend(["-filter_complex".into(), self.graph.clone()]);
        a.extend(["-map".into(), "[out]".into()]);
        a.extend(self.tail_args());
        a.push(self.temp.display().to_string());
        a
    }

    pub fn convert_args(&self, source: &Path) -> Vec<String> {
        let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-n", "-i"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        a.push(source.display().to_string());
        for extra in &self.bg_inputs {
            a.extend(extra.clone());
        }
        a.extend(["-filter_complex".into(), self.graph.clone()]);
        a.extend(["-map".into(), "[out]".into()]);
        a.extend(self.tail_args());
        a.push(self.temp.display().to_string());
        a
    }

    fn tail_args(&self) -> Vec<String> {
        if self.container == Container::Gif {
            return ["-an", "-c:v", "gif", "-loop", "0", "-f", "gif"]
                .into_iter()
                .map(str::to_owned)
                .collect();
        }
        let mut a: Vec<String> = vec![
            "-an".into(),
            "-c:v".into(),
            self.encoder.clone(),
            "-pix_fmt".into(),
            self.pixel_format.resolve(self.alpha).into(),
            "-g".into(),
            self.gop.to_string(),
        ];
        if self.lossless {
            a.extend(lossless_args(self));
        } else {
            a.extend(rate_args(self));
        }
        a.extend(self.preset.ffmpeg_args(&self.encoder, self.cpu_used));
        if let Some(tune) = self.tune.slug() {
            if self.encoder == "libx264" && !self.lossless {
                a.extend(["-tune".into(), tune.into()]);
            }
        }
        if let Some(profile) = self.profile.ffmpeg_value() {
            let valid = match self.codec {
                Codec::H264 => matches!(self.profile, Profile::High | Profile::High444),
                Codec::Vp9 => matches!(
                    self.profile,
                    Profile::Vp90 | Profile::Vp91 | Profile::Vp92 | Profile::Vp93
                ),
            };
            if valid {
                a.extend(["-profile:v".into(), profile.into()]);
            }
        }
        match self.encoder.as_str() {
            "libx264" => {
                if self.rate == RateControl::Cbr && !self.lossless {
                    a.push("-x264-params".into());
                    a.push("nal-hrd=cbr:force-cfr=1".into());
                }
            }
            "h264_nvenc" => {
                a.push("-rc".into());
                a.push(
                    if self.rate == RateControl::Cbr {
                        "cbr"
                    } else {
                        "vbr"
                    }
                    .into(),
                );
            }
            "libvpx-vp9" => {
                a.extend(["-row-mt".into(), "1".into()]);
                if self.alpha {
                    a.extend(["-auto-alt-ref".into(), "0".into()]);
                }
            }
            _ => {}
        }
        if self.container == Container::Mp4 {
            a.extend(["-movflags", "+faststart"].map(str::to_owned));
        }
        a.push("-f".into());
        a.push(self.container.muxer().into());
        a
    }
}

fn lossless_args(plan: &OutputPlan) -> Vec<String> {
    if plan.codec == Codec::Vp9 {
        vec!["-lossless".into(), "1".into(), "-b:v".into(), "0".into()]
    } else {
        vec!["-qp".into(), "0".into()]
    }
}

fn rate_args(plan: &OutputPlan) -> Vec<String> {
    let kbps = plan.video_kbps;
    match plan.rate {
        RateControl::Vbr => vec![
            "-b:v".into(),
            format!("{kbps}k"),
            "-maxrate".into(),
            format!("{}k", kbps * 3 / 2),
            "-bufsize".into(),
            format!("{}k", kbps * 2),
        ],
        RateControl::Cbr => vec![
            "-b:v".into(),
            format!("{kbps}k"),
            "-minrate".into(),
            format!("{kbps}k"),
            "-maxrate".into(),
            format!("{kbps}k"),
            "-bufsize".into(),
            format!("{kbps}k"),
        ],
        RateControl::Crf(q) => {
            if plan.codec == Codec::Vp9 {
                vec!["-crf".into(), q.to_string(), "-b:v".into(), "0".into()]
            } else {
                vec!["-crf".into(), q.to_string()]
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlanInput {
    pub source: Region,
    pub sources: Vec<Region>,
    pub source_fps: u32,
    pub dir: PathBuf,
    pub prefix: String,
    pub session: String,
    pub probe: ProbeCache,
    pub source_mode: crate::core::source::SourceMode,
    pub merge_layout: crate::core::source::MergeLayout,
    pub vi: bool,
    pub intermediate: Intermediate,
}

impl PlanInput {
    pub fn all_sources(&self) -> Vec<Region> {
        if self.sources.is_empty() {
            vec![self.source]
        } else {
            self.sources.clone()
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedPlan {
    pub session_id: String,
    pub source: Region,
    #[serde(default)]
    pub sources: Vec<Region>,
    #[serde(default)]
    pub merge_layout: crate::core::source::MergeLayout,
    #[serde(default)]
    pub intermediate: Intermediate,
    pub capture_fps: u32,
    pub mode: RunMode,
    pub outputs: Vec<OutputPlan>,
}

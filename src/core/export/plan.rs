use super::*;
use crate::Region;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
        let mut a: Vec<String> = vec![
            "-an".into(),
            "-c:v".into(),
            self.encoder.clone(),
            "-pix_fmt".into(),
            if self.alpha {
                "yuva420p".into()
            } else {
                "yuv420p".into()
            },
            "-g".into(),
            self.gop.to_string(),
        ];
        a.extend(rate_args(self));
        match self.encoder.as_str() {
            "libx264" => {
                a.extend(["-preset", "veryfast"].map(str::to_owned));
                if self.rate == RateControl::Cbr {
                    a.push("-x264-params".into());
                    a.push("nal-hrd=cbr:force-cfr=1".into());
                }
            }
            "h264_nvenc" => {
                a.extend(["-preset", "p4"].map(str::to_owned));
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
            "h264_qsv" | "h264_mf" => {
                a.extend(["-preset", "veryfast"].map(str::to_owned));
            }
            "libvpx-vp9" => {
                a.extend(
                    ["-deadline", "realtime", "-cpu-used", "8", "-row-mt", "1"].map(str::to_owned),
                );
                if self.alpha {
                    a.extend(["-auto-alt-ref", "0"].map(str::to_owned));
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
    pub capture_fps: u32,
    pub mode: RunMode,
    pub outputs: Vec<OutputPlan>,
}
#[allow(dead_code)]
impl ResolvedPlan {
    pub fn capture_size(&self) -> (i32, i32) {
        let merged = self.outputs.iter().find(|o| o.sources.len() > 1);
        match merged {
            Some(o) => (o.source_w as i32, o.source_h as i32),
            None => (self.source.w, self.source.h),
        }
    }
}

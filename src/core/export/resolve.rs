mod paths;
pub use paths::*;

use super::compose;
use super::*;
use crate::core::source::{MergeLayout, SourceMode};
use crate::Region;
use std::path::PathBuf;

pub use super::plan::{OutputPlan, PlanInput, ResolvedPlan};

fn capture_region(r: Region) -> Region {
    Region {
        w: ((r.w.max(1) + 1) & !1).max(2),
        h: ((r.h.max(1) + 1) & !1).max(2),
        ..r
    }
}

pub fn resolve(set: &ExportSet, input: &PlanInput) -> Result<ResolvedPlan, Vec<validate::Issue>> {
    let raw_sources = input.all_sources();
    if raw_sources.is_empty() || raw_sources.iter().any(|s| s.w < 2 || s.h < 2) {
        return Err(vec![validate::Issue {
            output: String::new(),
            code: validate::IssueCode::NoSources,
        }]);
    }
    let sources: Vec<Region> = raw_sources.iter().map(|s| capture_region(*s)).collect();
    let issues = validate::validate_source(
        set,
        (sources[0].w.max(2) as u32, sources[0].h.max(2) as u32),
        input.source_fps.max(1),
    );
    if validate::errors(&issues) > 0 {
        return Err(issues);
    }
    let source = super::frame::expand_region(input.source);
    let mut outputs = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    let specs = build_specs(set, &sources, input);
    if specs.len() > set.limit() || sources.len() > 1 && specs.len() > MAX_OUTPUTS {
        return Err(vec![validate::Issue {
            output: String::new(),
            code: validate::IssueCode::TooManyOutputs,
        }]);
    }
    for (index, (draft, group, suffix)) in specs.iter().enumerate() {
        let group = group.clone().unwrap_or_else(|| vec![source]);
        let (sw, sh) = source_dimensions(&group, input.merge_layout);
        outputs.push(resolve_output(
            draft, index, suffix, group, sw, sh, input, &mut used,
        ));
    }
    if outputs.is_empty() {
        return Err(vec![validate::Issue {
            output: String::new(),
            code: validate::IssueCode::NoEnabled,
        }]);
    }
    let capture_fps = outputs
        .iter()
        .map(|o| o.fps)
        .max()
        .unwrap_or(30)
        .min(input.source_fps.max(1));
    let mode = if sources.len() > 1 {
        RunMode::Simultaneous
    } else if outputs.iter().any(|o| o.container == Container::Gif)
        || (set.mode == RunMode::Auto
            && outputs.len() > 1
            && outputs.iter().any(|o| o.encoder.starts_with("lib")))
    {
        RunMode::Deferred
    } else {
        match set.mode {
            RunMode::Auto => decide_auto_mode(input, outputs.len()),
            other => other,
        }
    };
    Ok(ResolvedPlan {
        session_id: input.session.clone(),
        source,
        sources,
        merge_layout: input.merge_layout,
        intermediate: input.intermediate,
        capture_fps,
        mode,
        outputs,
    })
}

pub fn source_dimensions(sources: &[Region], layout: MergeLayout) -> (u32, u32) {
    let even = |v: i32| super::frame::even_up(v.max(1) as u32);
    if sources.len() <= 1 {
        return sources
            .first()
            .map(|s| (even(s.w), even(s.h)))
            .unwrap_or((2, 2));
    }
    let max_w = sources.iter().map(|s| s.w.max(2)).max().unwrap_or(2);
    let max_h = sources.iter().map(|s| s.h.max(2)).max().unwrap_or(2);
    let n = sources.len() as i32;
    match layout {
        MergeLayout::Pip => (even(max_w), even(max_h)),
        MergeLayout::Horizontal => (even(max_w * n), even(max_h)),
        MergeLayout::Vertical => (even(max_w), even(max_h * n)),
        MergeLayout::Grid => {
            let cols = (n as f64).sqrt().ceil() as i32;
            let rows = (n + cols - 1) / cols;
            (even(max_w * cols), even(max_h * rows))
        }
    }
}

pub fn decide_auto_mode(input: &PlanInput, outputs: usize) -> RunMode {
    let gpu_ready = input.probe.checked && (input.probe.nvenc || input.probe.qsv || input.probe.mf);
    if gpu_ready && outputs <= MAX_OUTPUTS {
        RunMode::Simultaneous
    } else {
        RunMode::Deferred
    }
}

struct OutputShape {
    width: u32,
    height: u32,
    fps: u32,
    encoder: String,
    rate: RateControl,
    video_kbps: u32,
    gop: u32,
}

fn effective_rate(
    draft: &OutputDraft,
    width: u32,
    height: u32,
    fps: u32,
    encoder: &str,
) -> (RateControl, u32) {
    let gpu = matches!(encoder, "h264_nvenc" | "h264_qsv" | "h264_mf");
    let quality = draft.quality;
    let preset = quality != Quality::Custom;
    let preset_kbps = || {
        quality
            .verified_kbps(width, height, fps, draft.encode.codec, encoder)
            .unwrap_or_else(|| quality.kbps(width, height, fps))
    };
    match draft.encode.rate {
        RateControl::Crf(q) => {
            if gpu {
                let kbps = if preset {
                    preset_kbps()
                } else {
                    draft.encode.video_kbps
                };
                (RateControl::Vbr, kbps)
            } else {
                let crf = if preset {
                    quality.crf(draft.encode.codec).unwrap_or(q)
                } else {
                    q
                };
                let kbps = if preset {
                    quality.kbps(width, height, fps)
                } else {
                    draft.encode.video_kbps
                };
                (RateControl::Crf(crf), kbps)
            }
        }
        rate => {
            let kbps = if preset {
                preset_kbps()
            } else {
                draft.encode.video_kbps
            };
            (rate, kbps)
        }
    }
}

fn output_shape(draft: &OutputDraft, sw: u32, sh: u32, input: &PlanInput) -> OutputShape {
    let (width, height) = super::frame::output_size(draft, Some((sw, sh)))
        .known()
        .unwrap_or((sw.max(2), sh.max(2)));
    let fps = if draft.fps_source {
        input.source_fps.clamp(1, 240)
    } else {
        draft.fps.clamp(1, 240)
    };
    let lossless = draft.encode.lossless
        || draft.quality == Quality::Lossless
        || matches!(draft.encode.rate, RateControl::Crf(0));
    let encoder = if lossless {
        if draft.encode.codec == Codec::Vp9 {
            "libvpx-vp9"
        } else {
            "libx264"
        }
        .to_owned()
    } else {
        pick_encoder(draft.encode.codec, draft.encode.encoder, &input.probe).to_owned()
    };
    let (rate, video_kbps) = effective_rate(draft, width, height, fps, &encoder);
    let gop = if draft.encode.gop == 0 {
        fps * 2
    } else {
        draft.encode.gop.clamp(1, 1200)
    };
    OutputShape {
        width,
        height,
        fps,
        encoder,
        rate,
        video_kbps,
        gop,
    }
}

fn output_paths(
    draft: &OutputDraft,
    index: usize,
    suffix: &str,
    input: &PlanInput,
    used: &mut std::collections::BTreeSet<String>,
) -> (PathBuf, PathBuf) {
    let out_dir = draft.file.dir.clone().unwrap_or_else(|| input.dir.clone());
    let prefix = if draft.file.prefix.trim().is_empty() {
        &input.prefix
    } else {
        &draft.file.prefix
    };
    let stem = file_stem(
        &draft.file.name,
        prefix,
        &input.session,
        suffix,
        index,
        &draft.name,
    );
    let stem = unique_stem(&out_dir, &stem, draft.encode.container.ext(), used);
    let final_path = out_dir.join(format!("{stem}.{}", draft.encode.container.ext()));
    let temp = temp_path(&final_path, used);
    (final_path, temp)
}

fn build_plan(
    draft: &OutputDraft,
    shape: OutputShape,
    sw: u32,
    sh: u32,
    group: Vec<Region>,
    input: &PlanInput,
    paths: (PathBuf, PathBuf),
) -> OutputPlan {
    let composition = draft.comp();
    let alpha = composition.background.is_transparent()
        && compose::alpha_supported(draft.encode.container, draft.encode.codec);
    let graph = compose::filter_complex(
        &composition,
        (sw, sh),
        (shape.width, shape.height),
        shape.fps,
    );
    let graph = if draft.encode.container == Container::Gif {
        let base = graph.trim_end_matches("[out]");
        format!("{base},fps={},split[g1][g2];[g1]palettegen=stats_mode=single[p];[g2][p]paletteuse=new=1[out]", shape.fps)
    } else {
        graph
    };
    let bg_inputs =
        compose::background_inputs(&composition, (shape.width, shape.height), shape.fps);
    let (final_path, temp) = paths;
    let _ = input;
    OutputPlan {
        output_id: draft.id.clone(),
        name: draft.name.clone(),
        source_w: sw,
        source_h: sh,
        width: shape.width,
        height: shape.height,
        fps: shape.fps,
        video_kbps: shape.video_kbps,
        audio_kbps: draft.audio.kbps,
        audio: draft.encode.container != Container::Gif
            && draft.audio.mode != AudioMode::Off
            && crate::settings::Settings::audio_available(),
        audio_mono: draft.audio.mono,
        audio_split: false,
        codec: draft.encode.codec,
        container: draft.encode.container,
        encoder: shape.encoder,
        rate: shape.rate,
        gop: shape.gop,
        preset: draft.encode.preset,
        cpu_used: draft.encode.cpu_used,
        tune: draft.encode.tune,
        pixel_format: draft.encode.pixel_format,
        profile: draft.encode.profile,
        lossless: draft.encode.lossless
            || draft.quality == Quality::Lossless
            || matches!(draft.encode.rate, RateControl::Crf(0)),
        composition,
        alpha,
        graph,
        bg_inputs,
        temp,
        final_path,
        sources: group,
    }
}
fn merged_name(name: &str, vi: bool) -> String {
    crate::i18n::labels::merged_name(name, crate::i18n::Language::from_vi(vi))
}

fn build_specs(
    set: &ExportSet,
    sources: &[Region],
    input: &PlanInput,
) -> Vec<(OutputDraft, Option<Vec<Region>>, String)> {
    let enabled: Vec<&OutputDraft> = set.enabled().collect();
    let n = sources.len();
    let mut specs: Vec<(OutputDraft, Option<Vec<Region>>, String)> = Vec::new();
    if n <= 1 {
        for (index, draft) in enabled.iter().enumerate() {
            specs.push((
                (*draft).clone(),
                Some(vec![sources[0]]),
                draft.sample_suffix(index),
            ));
        }
    } else {
        let add_separate = |specs: &mut Vec<(OutputDraft, Option<Vec<Region>>, String)>| {
            for (index, draft) in enabled.iter().enumerate() {
                for (si, s) in sources.iter().enumerate() {
                    let label = crate::core::source::Source::label_for(si);
                    let mut d = (*draft).clone();
                    d.id = format!("{}-{}", draft.id, label.to_lowercase());
                    d.name = format!("{} {}", draft.name, label);
                    let suffix = format!("{}-{}", draft.sample_suffix(index), label.to_lowercase());
                    specs.push((d, Some(vec![*s]), suffix));
                }
            }
        };
        let add_merged = |specs: &mut Vec<(OutputDraft, Option<Vec<Region>>, String)>| {
            for (index, draft) in enabled.iter().enumerate() {
                let mut d = (*draft).clone();
                d.id = format!("{}-merged", draft.id);
                d.name = merged_name(&draft.name, input.vi);
                let suffix = format!("{}-merged", draft.sample_suffix(index));
                specs.push((d, Some(sources.to_vec()), suffix));
            }
        };
        match input.source_mode {
            SourceMode::Auto | SourceMode::Merged => add_merged(&mut specs),
            SourceMode::Separate => add_separate(&mut specs),
            SourceMode::Both => {
                add_separate(&mut specs);
                add_merged(&mut specs);
            }
        }
    }

    specs
}

#[allow(clippy::too_many_arguments)]
fn resolve_output(
    draft: &OutputDraft,
    index: usize,
    suffix: &str,
    group: Vec<Region>,
    sw: u32,
    sh: u32,
    input: &PlanInput,
    used: &mut std::collections::BTreeSet<String>,
) -> OutputPlan {
    let shape = output_shape(draft, sw, sh, input);
    let paths = output_paths(draft, index, suffix, input, used);
    build_plan(draft, shape, sw, sh, group, input, paths)
}

fn pick_encoder(codec: Codec, pref: Encoder, probe: &ProbeCache) -> &'static str {
    if codec == Codec::Vp9 {
        return "libvpx-vp9";
    }
    match pref {
        Encoder::Cpu => "libx264",
        Encoder::Gpu => {
            if probe.nvenc {
                "h264_nvenc"
            } else if probe.qsv {
                "h264_qsv"
            } else if probe.mf {
                "h264_mf"
            } else {
                "libx264"
            }
        }
        Encoder::Auto => {
            if probe.checked && probe.nvenc {
                "h264_nvenc"
            } else if probe.checked && probe.qsv {
                "h264_qsv"
            } else if probe.checked && probe.mf {
                "h264_mf"
            } else {
                "libx264"
            }
        }
    }
}

pub fn estimate_mb_per_min(kbps: u32) -> f64 {
    kbps as f64 * 60.0 / 8000.0
}

#[cfg(test)]
mod tests;

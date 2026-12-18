use super::compose;
use super::*;
use crate::Region;
use std::path::{Path, PathBuf};

pub use super::plan::{OutputPlan, PlanInput, ResolvedPlan};

pub fn resolve(set: &ExportSet, input: &PlanInput) -> Result<ResolvedPlan, Vec<validate::Issue>> {
    let issues = validate::validate_source(
        set,
        (input.source.w.max(2) as u32, input.source.h.max(2) as u32),
        input.source_fps.max(1),
    );
    if validate::errors(&issues) > 0 {
        return Err(issues);
    }
    let source = Region {
        w: input.source.w & !1,
        h: input.source.h & !1,
        ..input.source
    };
    let (sw, sh) = (source.w as u32, source.h as u32);
    let mut outputs = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    for (index, draft) in set.enabled().enumerate() {
        outputs.push(resolve_output(draft, index, sw, sh, input, &mut used));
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
    Ok(ResolvedPlan {
        session_id: input.session.clone(),
        source,
        capture_fps,
        mode: set.mode,
        outputs,
    })
}
struct OutputShape {
    width: u32,
    height: u32,
    fps: u32,
    encoder: String,
    rate: RateControl,
    gop: u32,
}

fn output_shape(draft: &OutputDraft, sw: u32, sh: u32, input: &PlanInput) -> OutputShape {
    let width = if draft.follow_source {
        sw.max(2)
    } else {
        validate::round_even(draft.width)
    };
    let height = if draft.follow_source {
        sh.max(2)
    } else {
        validate::round_even(draft.height)
    };
    let fps = if draft.fps_source {
        input.source_fps.clamp(1, 120)
    } else {
        draft.fps.clamp(1, 120)
    };
    let encoder = pick_encoder(draft.encode.codec, draft.encode.encoder, &input.probe).to_owned();
    let rate = match (draft.encode.rate, encoder.as_str()) {
        (RateControl::Crf(_), "h264_nvenc" | "h264_qsv" | "h264_mf") => RateControl::Vbr,
        (rate, _) => rate,
    };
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
        gop,
    }
}

fn output_paths(
    draft: &OutputDraft,
    index: usize,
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
        &draft.sample_suffix(index),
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
        video_kbps: draft.encode.video_kbps,
        audio_kbps: draft.audio.kbps,
        audio: false,
        codec: draft.encode.codec,
        container: draft.encode.container,
        encoder: shape.encoder,
        rate: shape.rate,
        gop: shape.gop,
        composition,
        alpha,
        graph,
        bg_inputs,
        temp,
        final_path,
    }
}
fn resolve_output(
    draft: &OutputDraft,
    index: usize,
    sw: u32,
    sh: u32,
    input: &PlanInput,
    used: &mut std::collections::BTreeSet<String>,
) -> OutputPlan {
    let shape = output_shape(draft, sw, sh, input);
    let paths = output_paths(draft, index, input, used);
    build_plan(draft, shape, sw, sh, input, paths)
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

pub fn file_stem(
    template: &str,
    prefix: &str,
    session: &str,
    suffix: &str,
    index: usize,
    name: &str,
) -> String {
    let tpl = if template.trim().is_empty() {
        "{session}-{suffix}"
    } else {
        template
    };
    let mut stem = tpl
        .replace("{session}", session)
        .replace("{suffix}", suffix)
        .replace("{index}", &(index + 1).to_string())
        .replace("{name}", name)
        .replace(".{ext}", "")
        .replace("{ext}", "");
    if !prefix.trim().is_empty() {
        stem = format!("{}_{stem}", prefix.trim());
    }
    let cleaned: String = stem
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let mut out = cleaned.trim().trim_end_matches(['.', ' ']).to_owned();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    if out.is_empty() {
        out = format!("{session}-{suffix}");
    }
    if validate::reserved(&out) {
        out.insert_str(0, "file-");
    }
    out.chars().take(120).collect()
}

fn unique_stem(
    dir: &Path,
    stem: &str,
    ext: &str,
    used: &mut std::collections::BTreeSet<String>,
) -> String {
    let mut candidate = stem.to_owned();
    let mut n = 1;
    loop {
        let key = format!("{}-{candidate}.{ext}", dir.display()).to_lowercase();
        let exists = dir.join(format!("{candidate}.{ext}")).exists();
        if !exists && used.insert(key) {
            return candidate;
        }
        candidate = format!("{stem}-{n}");
        n += 1;
        if n > 999 {
            return candidate;
        }
    }
}

fn temp_path(final_path: &Path, used: &mut std::collections::BTreeSet<String>) -> PathBuf {
    let dir = final_path.parent().unwrap_or(Path::new("."));
    let stem = final_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let ext = final_path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "mp4".into());
    let mut candidate = dir.join(format!(".{stem}.part.{ext}"));
    let mut n = 1;
    while candidate.exists() || !used.insert(candidate.display().to_string().to_lowercase()) {
        candidate = dir.join(format!(".{stem}.part{n}.{ext}"));
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests;

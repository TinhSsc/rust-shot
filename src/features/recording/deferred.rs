use super::{
    manifest::{self, Manifest},
    multi::{
        self, publish, statuses, valid_container, BranchState, BranchStatus, OutputResult,
        SessionOutcome,
    },
    Control, Text,
};
use crate::{
    core::export::{Codec, Container, OutputPlan, RateControl, ResolvedPlan, RunMode},
    platform::bitmap::Bitmap,
    settings::preferences::KeepSource,
};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::Instant,
};

#[allow(dead_code)]
pub fn record(
    plan: ResolvedPlan,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
    grab: impl FnMut(&mut Bitmap) -> bool,
) -> SessionOutcome {
    record_with_keep(plan, control, statuses, t, grab, KeepSource::Off)
}

pub fn record_with_keep(
    plan: ResolvedPlan,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
    grab: impl FnMut(&mut Bitmap) -> bool,
    keep: KeepSource,
) -> SessionOutcome {
    let started = Instant::now();
    let dir = manifest::session_dir(&plan.session_id);
    let mut manifest = Manifest::from_plan(&plan);
    if let Err(e) = manifest.save() {
        return all_failed(plan, t, e, started);
    }
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return all_failed(plan, t, e.to_string(), started);
    }
    let source_path = dir.join("source.mp4");
    let _ = std::fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&plan).unwrap_or_default(),
    );
    let Some(source_output) = source_output(&plan, &dir, &source_path) else {
        return all_failed(plan, t, "no outputs".into(), started);
    };
    let source_plan = ResolvedPlan {
        session_id: plan.session_id.clone(),
        source: plan.source,
        sources: vec![plan.source],
        capture_fps: plan.capture_fps,
        mode: RunMode::Simultaneous,
        outputs: vec![source_output],
    };
    let source_status = statuses_of(&source_plan);
    let source = multi::run(source_plan, control, source_status, t, grab);
    if !source.all_saved() {
        let error = source
            .outputs
            .first()
            .and_then(|o| o.error.clone())
            .unwrap_or_else(|| "source failed".into());
        for entry in &mut manifest.outputs {
            entry.state = "failed".into();
            entry.error = Some(error.clone());
        }
        let _ = manifest.save();
        return all_failed(plan, t, error, started);
    }

    let mut results = Vec::new();
    for (index, output) in plan.outputs.iter().enumerate() {
        set(&statuses, index, |s| s.state = BranchState::Running);
        let result = convert_one(output, &source_path, t);
        manifest.set_output(
            &output.output_id,
            if result.state == BranchState::Saved {
                "saved"
            } else {
                "failed"
            },
            Some(&result.path),
            result.error.clone(),
        );
        set(&statuses, index, |s| {
            s.state = result.state;
            s.frames = 0;
        });
        results.push(result);
    }
    let mut outcome = SessionOutcome {
        session_id: plan.session_id.clone(),
        outputs: results,
        elapsed_ms: started.elapsed().as_millis() as u64,
        source: Some(source_path.clone()),
        interrupted: false,
    };
    outcome.outputs.sort_by_key(|o| {
        plan.outputs
            .iter()
            .position(|p| p.output_id == o.output_id)
            .unwrap_or(0)
    });
    let now = manifest::now_secs();
    manifest.mark_settled(now);
    if outcome.all_saved() && manifest.cleanup_source(keep, now) {
        outcome.source = None;
    }
    outcome
}

#[derive(Clone, Debug, Default)]
pub struct RetryOptions {
    pub dir: Option<PathBuf>,
    pub name: Option<String>,
    pub keep: KeepSource,
}

#[allow(dead_code)]
pub fn convert_all(plan: &ResolvedPlan, t: Text) -> Result<Vec<OutputResult>, String> {
    let source = manifest::session_dir(&plan.session_id).join("source.mp4");
    if !source.is_file() {
        return Err("missing source recording".into());
    }
    Ok(plan
        .outputs
        .iter()
        .map(|output| convert_one(output, &source, t))
        .collect())
}

pub fn retry_failed(
    session: &str,
    t: Text,
    options: RetryOptions,
) -> Result<Vec<OutputResult>, String> {
    let dir = manifest::session_dir(session);
    let bytes = std::fs::read(dir.join("plan.json")).map_err(|e| e.to_string())?;
    let plan: ResolvedPlan = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut manifest = Manifest::load(session).unwrap_or_else(|| Manifest::from_plan(&plan));
    let source = manifest.source_path.clone();
    if !source.is_file() {
        return Err("missing source recording".into());
    }
    let failed: Vec<&OutputPlan> = plan
        .outputs
        .iter()
        .filter(|o| {
            manifest
                .outputs
                .iter()
                .find(|e| e.output_id == o.output_id)
                .is_none_or(|e| e.state != "saved")
        })
        .collect();
    if failed.is_empty() {
        return Ok(Vec::new());
    }
    let mut results = Vec::new();
    for output in failed {
        let mut adjusted = output.clone();
        if let Some(dir) = &options.dir {
            let name = options.name.clone().unwrap_or_else(|| {
                output
                    .final_path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| format!("{}.{}", output.output_id, output.container.ext()))
            });
            adjusted.final_path = crate::settings::preferences::unique_path(dir.join(name));
            adjusted.temp = adjusted.final_path.with_file_name(format!(
                ".{}.part.{}",
                adjusted.output_id,
                adjusted.container.ext()
            ));
        } else if let Some(name) = &options.name {
            let dir = output.final_path.parent().unwrap_or(Path::new("."));
            adjusted.final_path = crate::settings::preferences::unique_path(dir.join(name));
            adjusted.temp = adjusted.final_path.with_file_name(format!(
                ".{}.part.{}",
                adjusted.output_id,
                adjusted.container.ext()
            ));
        }
        let result = convert_one(&adjusted, &source, t);
        manifest.set_output(
            &result.output_id,
            if result.state == BranchState::Saved {
                "saved"
            } else {
                "failed"
            },
            Some(&result.path),
            result.error.clone(),
        );
        results.push(result);
    }
    let now = manifest::now_secs();
    manifest.mark_settled(now);
    manifest.cleanup_source(options.keep, now);
    Ok(results)
}

fn source_output(plan: &ResolvedPlan, dir: &Path, source_path: &Path) -> Option<OutputPlan> {
    let first = plan.outputs.first()?.clone();
    Some(OutputPlan {
        width: plan.source.w as u32,
        height: plan.source.h as u32,
        fps: plan.capture_fps,
        graph: "[0:v]format=yuv420p[out]".into(),
        bg_inputs: Vec::new(),
        alpha: false,
        encoder: "libx264".into(),
        rate: RateControl::Crf(16),
        gop: plan.capture_fps * 2,
        container: Container::Mp4,
        codec: Codec::H264,
        video_kbps: 20_000,
        temp: dir.join(".source.part.mp4"),
        final_path: source_path.to_path_buf(),
        ..first
    })
}

fn convert_one(output: &OutputPlan, source: &std::path::Path, t: Text) -> OutputResult {
    if let Some(parent) = output.final_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Some(parent) = output.temp.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let args = output.convert_args(source);
    let run = Command::new("ffmpeg.exe")
        .creation_flags(0x08000000)
        .args(&args)
        .output();
    let ok = match &run {
        Ok(o) => o.status.success(),
        Err(_) => false,
    } && valid_container(&output.temp, output.container.ext())
        && super::verify_decode(&output.temp);
    match (ok, publish(&output.temp, &output.final_path)) {
        (true, Ok(path)) => OutputResult {
            output_id: output.output_id.clone(),
            path,
            state: BranchState::Saved,
            frames: 0,
            duplicated: 0,
            skipped: 0,
            error: None,
            recoverable: false,
        },
        (_, publish) => {
            let mut error = match &run {
                Ok(o) => String::from_utf8_lossy(&o.stderr).trim().to_owned(),
                Err(e) => e.to_string(),
            };
            if error.is_empty() {
                error = match publish {
                    Err(e) => e,
                    _ => t.capture_fail.to_owned(),
                };
            }
            OutputResult {
                output_id: output.output_id.clone(),
                path: output.final_path.clone(),
                state: BranchState::Failed,
                frames: 0,
                duplicated: 0,
                skipped: 0,
                error: Some(error),
                recoverable: true,
            }
        }
    }
}

#[allow(dead_code)]
pub fn plan_path(session: &str) -> PathBuf {
    manifest::session_dir(session).join("plan.json")
}

#[allow(dead_code)]
fn session_dir(session: &str) -> PathBuf {
    manifest::session_dir(session)
}

fn statuses_of(plan: &ResolvedPlan) -> Arc<Mutex<Vec<BranchStatus>>> {
    statuses(plan)
}

fn set(statuses: &Arc<Mutex<Vec<BranchStatus>>>, index: usize, f: impl FnOnce(&mut BranchStatus)) {
    if let Ok(mut all) = statuses.lock() {
        if let Some(s) = all.get_mut(index) {
            f(s);
        }
    }
}

fn all_failed(plan: ResolvedPlan, t: Text, error: String, started: Instant) -> SessionOutcome {
    SessionOutcome {
        outputs: plan
            .outputs
            .iter()
            .map(|o| OutputResult {
                output_id: o.output_id.clone(),
                path: o.final_path.clone(),
                state: BranchState::Failed,
                frames: 0,
                duplicated: 0,
                skipped: 0,
                error: Some(error.clone()),
                recoverable: true,
            })
            .collect(),
        session_id: plan.session_id,
        elapsed_ms: started.elapsed().as_millis() as u64,
        source: None,
        interrupted: true,
    }
    .with_text(t)
}

impl SessionOutcome {
    fn with_text(self, _t: Text) -> Self {
        self
    }
}

#[cfg(test)]
mod tests;

use super::{
    multi::{
        self, publish, statuses, valid_container, BranchState, BranchStatus, OutputResult,
        SessionOutcome,
    },
    Control, Text,
};
use crate::{
    core::export::{Codec, Container, OutputPlan, RateControl, ResolvedPlan, RunMode},
    platform::bitmap::Bitmap,
};
use std::{
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::Instant,
};

pub fn record(
    plan: ResolvedPlan,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
    grab: impl FnMut(&mut Bitmap) -> bool,
) -> SessionOutcome {
    let started = Instant::now();
    let dir = session_dir(&plan.session_id);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return all_failed(plan, t, e.to_string(), started);
    }
    let source_path = dir.join("source.mp4");
    let _ = std::fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&plan).unwrap_or_default(),
    );
    let Some(first) = plan.outputs.first().cloned() else {
        return all_failed(plan, t, "no outputs".into(), started);
    };
    let source_output = OutputPlan {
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
        final_path: source_path.clone(),
        ..first
    };
    let source_plan = ResolvedPlan {
        session_id: plan.session_id.clone(),
        source: plan.source,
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
        return all_failed(plan, t, error, started);
    }

    let mut results = Vec::new();
    for (index, output) in plan.outputs.iter().enumerate() {
        set(&statuses, index, |s| s.state = BranchState::Running);
        let result = convert_one(output, &source_path, t);
        set(&statuses, index, |s| {
            s.state = result.state;
            s.frames = 0;
        });
        results.push(result);
    }
    let mut outcome = SessionOutcome {
        session_id: plan.session_id,
        outputs: results,
        elapsed_ms: started.elapsed().as_millis() as u64,
        source: Some(source_path),
    };
    outcome.outputs.sort_by_key(|o| {
        plan.outputs
            .iter()
            .position(|p| p.output_id == o.output_id)
            .unwrap_or(0)
    });
    outcome
}

pub fn convert_all(plan: &ResolvedPlan, t: Text) -> Result<Vec<OutputResult>, String> {
    let source = session_dir(&plan.session_id).join("source.mp4");
    if !source.is_file() {
        return Err("missing source recording".into());
    }
    Ok(plan
        .outputs
        .iter()
        .map(|output| convert_one(output, &source, t))
        .collect())
}

fn convert_one(output: &OutputPlan, source: &std::path::Path, t: Text) -> OutputResult {
    if let Some(parent) = output.final_path.parent() {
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
    } && valid_container(&output.temp, output.container.ext());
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

pub fn plan_path(session: &str) -> PathBuf {
    session_dir(session).join("plan.json")
}

fn session_dir(session: &str) -> PathBuf {
    crate::settings::preferences::config()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("sessions")
        .join(session.replace(['\\', '/', ':'], "-"))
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
    }
    .with_text(t)
}

impl SessionOutcome {
    fn with_text(self, _t: Text) -> Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::export::{catalog, ExportSet, OutputDraft, ProbeCache};
    use crate::core::export::{plan::PlanInput, resolve};

    fn paint(bitmap: &mut Bitmap, tick: u32) {
        let x0 = (tick * 4) % 280;
        let pixels = bitmap.pixels();
        for y in 0..180usize {
            for x in 0..320usize {
                let base = if ((x0 as usize)..(x0 as usize + 40)).contains(&x) {
                    0x00FF_FFFFu32
                } else {
                    0x0020_3040
                };
                pixels[y * 320 + x] = base ^ ((y as u32 & 0x1F) << 8);
            }
        }
    }

    #[test]
    fn source_then_convert_end_to_end() {
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-deferred-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("cfg");
        let _env = crate::core::export::env_lock();
        let _cfg = crate::core::export::set_config_dir(&cfg);

        let mut a = catalog::draft_from_preset("youtube.low", "a", "one").unwrap();
        a.follow_source = true;
        a.fps = 30;
        a.fps_source = false;
        a.encode.video_kbps = 600;
        let mut b = OutputDraft {
            id: "b".into(),
            name: "B".into(),
            follow_source: true,
            fps: 30,
            fps_source: false,
            ..Default::default()
        };
        b.encode.video_kbps = 600;
        b.encode.container = Container::Mkv;
        b.encode.codec = Codec::H264;
        b.file.suffix = "two".into();
        let set = ExportSet {
            template: "deferred".into(),
            mode: RunMode::Deferred,
            outputs: vec![a, b],
        };
        let plan = resolve::resolve(
            &set,
            &PlanInput {
                source: crate::Region {
                    x: 0,
                    y: 0,
                    w: 320,
                    h: 180,
                },
                source_fps: 30,
                dir: dir.join("out"),
                prefix: "d".into(),
                session: "dsess".into(),
                probe: ProbeCache::default(),
            },
        )
        .unwrap();
        let control = Control::default();
        let stop = control.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut ready = Some(tx);
        let stopper = std::thread::spawn(move || {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(15));
            std::thread::sleep(std::time::Duration::from_millis(900));
            stop.stop();
        });
        let mut tick = 0u32;
        let statuses = statuses(&plan);
        let out = record(
            plan,
            control,
            statuses,
            *crate::i18n::Language::Vi.text(),
            |bmp| {
                tick += 1;
                paint(bmp, tick);
                if let Some(tx) = ready.take() {
                    let _ = tx.send(());
                }
                true
            },
        );
        drop(ready);
        stopper.join().unwrap();
        let source = out.source.clone().expect("source retained");
        assert_eq!(out.saved(), 2, "{:?}", out.outputs);
        assert!(source.is_file());
        assert!(source.with_file_name("plan.json").is_file());
        for output in &out.outputs {
            assert!(output.path.is_file(), "{:?}", output);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

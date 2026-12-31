use super::compose::merge_frame;
use super::{BranchState, BranchStatus, OutputResult, SessionOutcome};
use crate::core::export::{OutputPlan, ResolvedPlan};
use crate::core::source::MergeLayout;
use crate::features::recording::feed::{due_frames, frame_delay, Feed};
use crate::features::recording::{Control, Text};
use crate::platform::bitmap::Bitmap;
use crate::Region;
use std::{
    collections::HashMap,
    path::Path,
    process::{Child, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

pub(super) fn set_status(
    statuses: &Arc<Mutex<Vec<BranchStatus>>>,
    index: usize,
    f: impl FnOnce(&mut BranchStatus),
) {
    if let Ok(mut all) = statuses.lock() {
        if let Some(s) = all.get_mut(index) {
            f(s);
        }
    }
}

pub fn statuses(plan: &ResolvedPlan) -> Arc<Mutex<Vec<BranchStatus>>> {
    Arc::new(Mutex::new(
        plan.outputs
            .iter()
            .map(|_o| BranchStatus {
                state: BranchState::Preparing,
                frames: 0,
                duplicated: 0,
                skipped: 0,
            })
            .collect(),
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum StreamKey {
    Single(usize),
    Merged,
}

fn normalize(r: Region) -> Region {
    Region {
        w: ((r.w.max(1) + 1) & !1).max(2),
        h: ((r.h.max(1) + 1) & !1).max(2),
        ..r
    }
}

fn stream_keys(plan: &ResolvedPlan, sources: &[Region]) -> Vec<StreamKey> {
    plan.outputs
        .iter()
        .map(|o| {
            if o.sources.len() > 1 {
                StreamKey::Merged
            } else {
                let want = o.sources.first().copied().map(normalize);
                let idx = want
                    .and_then(|w| sources.iter().position(|s| *s == w))
                    .unwrap_or(0);
                StreamKey::Single(idx)
            }
        })
        .collect()
}

/// Single-capture callback variant kept for existing callers/tests.
pub fn run(
    plan: ResolvedPlan,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
    mut grab: impl FnMut(&mut Bitmap) -> bool,
) -> SessionOutcome {
    run_sources(plan, control, statuses, t, |_, bmp| grab(bmp))
}

/// Record a resolved plan, grabbing each source area through `capture(index,
/// bitmap)`. Outputs whose source group has several regions receive a canvas
/// composed in Rust (grid/horizontal/vertical/PIP); separate outputs receive
/// their own area frame.

fn finish(plan: ResolvedPlan, outputs: Vec<OutputResult>, started: Instant) -> SessionOutcome {
    let interrupted = outputs
        .iter()
        .any(|o| o.state != BranchState::Saved && o.error.is_some());
    SessionOutcome {
        session_id: plan.session_id,
        outputs,
        elapsed_ms: started.elapsed().as_millis() as u64,
        source: None,
        interrupted,
    }
}

fn spawn(output: &OutputPlan, t: &Text) -> Result<(Child, crate::core::ffmpeg::Guard), String> {
    let dir = output.final_path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if free_bytes(dir) < 16 * 1024 * 1024 {
        return Err(std::io::Error::from_raw_os_error(112).to_string());
    }
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        return Err(t.ffmpeg_fail.to_owned());
    };
    let child = guard
        .command()
        .args(output.ffmpeg_args())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} · {e}", t.ffmpeg_fail))?;
    Ok((child, guard))
}

fn free_bytes(dir: &Path) -> u64 {
    let dir: Vec<u16> = dir
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut free = 0u64;
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            dir.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        0
    } else {
        free
    }
}

include!("run_run_sources_1.rsinc");

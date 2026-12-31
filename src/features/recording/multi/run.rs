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
pub fn run_sources(
    plan: ResolvedPlan,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
    mut capture: impl FnMut(usize, &mut Bitmap) -> bool,
) -> SessionOutcome {
    let started = Instant::now();
    let sources: Vec<Region> = if plan.sources.is_empty() {
        vec![normalize(plan.source)]
    } else {
        plan.sources.iter().map(|r| normalize(*r)).collect()
    };
    let mut results: Vec<OutputResult> = plan
        .outputs
        .iter()
        .map(|o| OutputResult {
            output_id: o.output_id.clone(),
            path: o.final_path.clone(),
            state: BranchState::Failed,
            frames: 0,
            duplicated: 0,
            skipped: 0,
            error: None,
            recoverable: false,
        })
        .collect();
    let keys = stream_keys(&plan, &sources);
    let mut feed_index: HashMap<StreamKey, usize> = HashMap::new();
    let mut feed_keys: Vec<StreamKey> = Vec::new();
    let mut feeds: Vec<Arc<Feed>> = Vec::new();
    let mut output_feeds: Vec<Arc<Feed>> = Vec::with_capacity(keys.len());
    for key in &keys {
        let idx = *feed_index.entry(*key).or_insert_with(|| {
            feeds.push(Arc::new(Feed::new()));
            feed_keys.push(*key);
            feeds.len() - 1
        });
        output_feeds.push(feeds[idx].clone());
    }
    let merged_dims: Option<(usize, usize)> = plan
        .outputs
        .iter()
        .find(|o| o.sources.len() > 1)
        .map(|o| (o.source_w.max(2) as usize, o.source_h.max(2) as usize));
    let mut branches = Vec::new();
    let mut failed_spawn = false;
    for (index, output) in plan.outputs.iter().enumerate() {
        match spawn(output, &t) {
            Ok((child, guard)) => branches.push((
                index,
                output.clone(),
                child,
                guard,
                output_feeds[index].clone(),
            )),
            Err(e) => {
                failed_spawn = true;
                results[index].error = Some(e);
                set_status(&statuses, index, |s| s.state = BranchState::Failed);
            }
        }
    }
    if failed_spawn || branches.is_empty() {
        for (_, _, mut child, _guard, _) in branches {
            let _ = child.kill();
            let _ = child.wait();
        }
        for (index, result) in results.iter_mut().enumerate() {
            result.state = BranchState::Failed;
            result.error.get_or_insert_with(|| t.capture_fail.into());
            set_status(&statuses, index, |s| s.state = BranchState::Failed);
        }
        for feed in &feeds {
            feed.close();
        }
        return finish(plan, results, started);
    }
    let handles: Vec<_> = branches
        .into_iter()
        .map(|(index, output, child, guard, feed)| {
            let ctl = control.clone();
            let statuses = statuses.clone();
            let text = t;
            thread::spawn(move || {
                super::branch::branch(index, output, child, guard, feed, ctl, statuses, text)
            })
        })
        .collect();
    let mut bitmaps: Vec<Bitmap> = Vec::with_capacity(sources.len());
    for s in &sources {
        match Bitmap::new(s.w, s.h) {
            Ok(b) => bitmaps.push(b),
            Err(e) => {
                for (index, result) in results.iter_mut().enumerate() {
                    result.error = Some(e.to_string());
                    set_status(&statuses, index, |st| st.state = BranchState::Failed);
                }
                control.stop();
                for feed in &feeds {
                    feed.close();
                }
                for h in handles {
                    let _ = h.join();
                }
                return finish(plan, results, started);
            }
        }
    }
    let mut canvas = merged_dims.map(|(w, h)| vec![0u8; w * h * 4]);
    control.begin();
    // Wait for all ffmpeg branches to consume their first frame on a separate
    // thread so the producer never stalls (and drops leading frames) during
    // startup. Audio and UI readiness still wait for `control.ready()`.
    let ready_control = control.clone();
    let ready_statuses = statuses.clone();
    let ready_thread = thread::spawn(move || {
        let wait = Instant::now();
        while wait.elapsed() < Duration::from_millis(600) {
            let ready = ready_statuses
                .lock()
                .map(|s| {
                    s.iter()
                        .all(|b| b.frames > 0 || b.state == BranchState::Failed)
                })
                .unwrap_or(false);
            if ready || ready_control.snapshot().stopped {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        ready_control.mark_ready();
    });
    let mut produced = 0u64;
    let mut captured = 0u64;
    let fps = plan.capture_fps.max(1);
    let layout: MergeLayout = plan.merge_layout;
    loop {
        let s = control.snapshot();
        if s.stopped {
            break;
        }
        let due = due_frames(s.elapsed, fps);
        if due > produced {
            let mut ok = true;
            for (i, bmp) in bitmaps.iter_mut().enumerate() {
                if !capture(i, bmp) {
                    ok = false;
                    break;
                }
            }
            if !ok {
                for (index, result) in results.iter_mut().enumerate() {
                    result.error = Some(t.read_fail.into());
                    set_status(&statuses, index, |st| st.state = BranchState::Failed);
                }
                control.stop();
                break;
            }
            captured += 1;
            produced = due;
            for (feed_pos, feed) in feeds.iter().enumerate() {
                match feed_keys[feed_pos] {
                    StreamKey::Single(i) => {
                        if let Some(bmp) = bitmaps.get_mut(i) {
                            feed.publish_bytes(produced, bmp.bytes());
                        }
                    }
                    StreamKey::Merged => {
                        if let (Some((mw, mh)), Some(buf)) = (merged_dims, canvas.as_mut()) {
                            let frames: Vec<(&[u8], usize, usize)> = bitmaps
                                .iter_mut()
                                .map(|b| {
                                    let (w, h) = b.size();
                                    (b.bytes(), w as usize, h as usize)
                                })
                                .collect();
                            merge_frame(buf, mw, mh, &frames, layout);
                            feed.publish_bytes(produced, buf);
                        }
                    }
                }
            }
            continue;
        }
        if s.paused {
            control.wait_until(Duration::from_secs(1), |s| s.paused && !s.stopped);
        } else {
            let delay = frame_delay(produced, fps, s.elapsed);
            control.wait_until(delay, |s| {
                !s.paused && !s.stopped && due_frames(s.elapsed, fps) <= produced
            });
        }
    }
    control.stop();
    let _ = ready_thread.join();
    for feed in &feeds {
        feed.close();
    }
    drop(bitmaps);
    drop(canvas);
    crate::logging::event(
        "VIDEO",
        &format!("fps={fps} ticks={produced} captured={captured}"),
    );
    for handle in handles {
        if let Ok(result) = handle.join() {
            crate::logging::event(
                "VIDEO",
                &format!(
                    "frames={} duplicated={} skipped={}",
                    result.frames, result.duplicated, result.skipped
                ),
            );
            if let Some(index) = plan
                .outputs
                .iter()
                .position(|o| o.output_id == result.output_id)
            {
                results[index] = result;
            }
        }
    }
    finish(plan, results, started)
}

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

use super::run::set_status;
use super::{publish::publish, BranchState, BranchStatus, OutputResult};
use crate::core::export::OutputPlan;
use crate::features::recording::feed::{due_frames, frame_delay, Feed};
use crate::features::recording::{Control, Snapshot, Text};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ExitStatus},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[allow(clippy::too_many_arguments)]
pub(super) fn branch(
    index: usize,
    output: OutputPlan,
    mut child: Child,
    _guard: crate::core::ffmpeg::Guard,
    feed: Arc<Feed>,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
) -> OutputResult {
    let Some(mut pipe) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return failed(output, index, &statuses, "stdin".into(), false);
    };
    let log = child.stderr.take().map(|err| {
        thread::spawn(move || {
            BufReader::new(err)
                .lines()
                .map_while(Result::ok)
                .last()
                .unwrap_or_default()
        })
    });
    set_status(&statuses, index, |s| s.state = BranchState::Running);
    let (counts, early) = pump_branch(
        index, output.fps, &feed, &control, &statuses, &mut pipe, &mut child,
    );
    set_status(&statuses, index, |s| s.state = BranchState::Finalizing);
    drop(pipe);
    let exit = match early {
        Some(status) => Ok(status.success()),
        None => wait_status(&mut child, Duration::from_secs(15), &t),
    };
    let error = log.and_then(|h| h.join().ok()).unwrap_or_default();
    finish_branch(&output, index, &statuses, counts, exit, error, &t)
}

struct Counts {
    written: u64,
    duplicated: u64,
    skipped: u64,
    broken: bool,
}

#[allow(clippy::too_many_arguments)]
fn pump_branch(
    index: usize,
    output_fps: u32,
    feed: &Feed,
    control: &Control,
    statuses: &Arc<Mutex<Vec<BranchStatus>>>,
    pipe: &mut impl Write,
    child: &mut Child,
) -> (Counts, Option<ExitStatus>) {
    let mut last: Option<Arc<Vec<u8>>> = None;
    let (mut seen, mut used_seq) = (0u64, 0u64);
    let (mut written, mut duplicated, mut skipped) = (0u64, 0u64, 0u64);
    let rate = output_fps.max(1);
    let catchup = (rate as u64) * 3;
    let (mut broken, mut early) = (false, None);
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            broken = true;
            early = Some(status);
            break;
        }
        let (seq, latest) = feed.latest();
        if seq > seen {
            seen = seq;
            if let Some(frame) = latest {
                if let Some(old) = last.replace(frame) {
                    feed.recycle(old);
                }
            }
        }
        let s = control.snapshot();
        let due = due_frames(s.elapsed, rate);
        let Some(frame) = last.clone() else {
            if s.stopped || feed.is_closed() {
                break;
            }
            feed.wait_newer(seen, Duration::from_millis(20));
            continue;
        };
        if s.stopped && written >= due {
            break;
        }
        if written == 0 {
            if s.stopped {
                break;
            }
            if pipe.write_all(&frame).is_err() {
                broken = true;
                break;
            }
            written = 1;
            used_seq = seen;
        }
        if written < due {
            if !s.paused
                && !s.stopped
                && seen == used_seq
                && feed.wait_newer(seen, Duration::from_millis(6))
            {
                continue;
            }
            let result = write_due(
                pipe,
                &frame,
                due,
                written,
                seen,
                used_seq,
                catchup,
                &mut duplicated,
                &mut skipped,
            );
            written = result.written;
            used_seq = result.used_seq;
            broken = result.broken;
        }
        branch_status(index, statuses, control, written, duplicated, skipped);
        if broken || (s.stopped && written >= due) {
            break;
        }
        if written >= due {
            wait_branch(control, written, rate, s);
        }
    }
    (
        Counts {
            written,
            duplicated,
            skipped,
            broken,
        },
        early,
    )
}
fn wait_branch(control: &Control, written: u64, rate: u32, s: Snapshot) {
    if s.stopped {
        return;
    }
    if s.paused {
        control.wait_until(Duration::from_millis(100), |s| s.paused && !s.stopped);
    } else {
        let delay = frame_delay(written, rate, s.elapsed);
        control.wait_until(delay, |s| {
            !s.paused && !s.stopped && due_frames(s.elapsed, rate) <= written
        });
    }
}
fn branch_status(
    index: usize,
    statuses: &Arc<Mutex<Vec<BranchStatus>>>,
    control: &Control,
    written: u64,
    duplicated: u64,
    skipped: u64,
) {
    set_status(statuses, index, |status| {
        status.state = if control.snapshot().paused {
            BranchState::Paused
        } else {
            BranchState::Running
        };
        status.frames = written;
        status.duplicated = duplicated;
        status.skipped = skipped;
    });
}

struct DueResult {
    written: u64,
    used_seq: u64,
    broken: bool,
}
#[allow(clippy::too_many_arguments)]
fn write_due(
    pipe: &mut impl Write,
    frame: &[u8],
    due: u64,
    mut written: u64,
    seen: u64,
    mut used_seq: u64,
    catchup: u64,
    duplicated: &mut u64,
    skipped: &mut u64,
) -> DueResult {
    let mut broken = false;
    while written < due {
        if due - written > catchup && written > 0 {
            *skipped += due - written - catchup;
            written = due - catchup;
        }
        if written > 0 && seen == used_seq {
            *duplicated += 1;
        } else if written > 0 {
            used_seq = seen;
        }
        if pipe.write_all(frame).is_err() {
            broken = true;
            break;
        }
        written += 1;
    }
    DueResult {
        written,
        used_seq,
        broken,
    }
}

fn wait_status(child: &mut Child, timeout: Duration, t: &Text) -> Result<bool, String> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(30)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(t.timeout.to_owned());
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.to_string());
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_branch(
    output: &OutputPlan,
    index: usize,
    statuses: &Arc<Mutex<Vec<BranchStatus>>>,
    counts: Counts,
    exit: Result<bool, String>,
    error: String,
    t: &Text,
) -> OutputResult {
    let valid = !counts.broken
        && exit.as_ref().is_ok_and(|ok| *ok)
        && counts.written > 0
        && super::super::verify_video(&output.temp, output.container.ext())
        && super::super::verify_decode(&output.temp);
    if !valid {
        let detail = if error.is_empty() {
            t.capture_fail.to_owned()
        } else {
            error
        };
        let mut result = failed(output.clone(), index, statuses, detail, true);
        result.frames = counts.written;
        result.duplicated = counts.duplicated;
        result.skipped = counts.skipped;
        return result;
    }
    match publish(&output.temp, &output.final_path) {
        Ok(path) => {
            set_status(statuses, index, |s| {
                s.state = BranchState::Saved;
                s.frames = counts.written;
            });
            OutputResult {
                output_id: output.output_id.clone(),
                path,
                state: BranchState::Saved,
                frames: counts.written,
                duplicated: counts.duplicated,
                skipped: counts.skipped,
                error: None,
                recoverable: false,
                warnings: Vec::new(),
            }
        }
        Err(e) => {
            let mut result = failed(output.clone(), index, statuses, e, true);
            result.frames = counts.written;
            result.duplicated = counts.duplicated;
            result.skipped = counts.skipped;
            result
        }
    }
}

fn failed(
    output: OutputPlan,
    index: usize,
    statuses: &Arc<Mutex<Vec<BranchStatus>>>,
    error: String,
    recoverable: bool,
) -> OutputResult {
    set_status(statuses, index, |s| s.state = BranchState::Failed);
    OutputResult {
        output_id: output.output_id,
        path: output.final_path,
        state: BranchState::Failed,
        frames: 0,
        duplicated: 0,
        skipped: 0,
        error: Some(error),
        recoverable,
        warnings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::recording::feed::Feed;
    use crate::features::recording::Control;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    #[test]
    fn write_due_skips_catchup_and_counts_duplicates() {
        let mut pipe = Vec::new();
        let mut duplicated = 0u64;
        let mut skipped = 0u64;
        let result = write_due(
            &mut pipe,
            &[7u8; 4],
            100,
            10,
            1,
            1,
            30,
            &mut duplicated,
            &mut skipped,
        );
        assert_eq!(result.written, 100);
        assert!(!result.broken);
        assert_eq!(skipped, 60);
        assert_eq!(pipe.len(), 30 * 4);
        assert!(duplicated >= 29);
    }
    fn sleeper() -> Child {
        Command::new("cmd")
            .args(["/C", "ping -n 30 127.0.0.1 >nul"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }
    fn frame_feed() -> Feed {
        let feed = Feed::new();
        feed.publish(1, Arc::new(vec![1u8; 16]));
        feed
    }
    fn running_status() -> Arc<Mutex<Vec<BranchStatus>>> {
        Arc::new(Mutex::new(vec![BranchStatus {
            state: BranchState::Running,
            frames: 0,
            duplicated: 0,
            skipped: 0,
        }]))
    }
    #[test]
    fn pump_branch_writes_no_frame_when_stopped_before_first_frame() {
        for delay in [0u64, 100] {
            let mut child = sleeper();
            let feed = frame_feed();
            let control = Control::default();
            control.begin();
            if delay > 0 {
                thread::sleep(Duration::from_millis(delay));
            }
            control.stop();
            let statuses = running_status();
            let mut pipe = Vec::<u8>::new();
            let (counts, early) =
                pump_branch(0, 30, &feed, &control, &statuses, &mut pipe, &mut child);
            let _ = child.kill();
            let _ = child.wait();
            assert_eq!(counts.written, 0, "delay {delay}");
            assert!(!counts.broken);
            assert!(early.is_none());
            assert!(pipe.is_empty(), "no fake frame for delay {delay}");
        }
    }
    #[test]
    fn pump_branch_stops_midway_with_written_frames() {
        let mut child = sleeper();
        let feed = frame_feed();
        let control = Control::default();
        control.begin();
        let statuses = running_status();
        let ctl = control.clone();
        let st = statuses.clone();
        let handle = thread::spawn(move || {
            let mut pipe = Vec::<u8>::new();
            let (counts, early) = pump_branch(0, 30, &feed, &ctl, &st, &mut pipe, &mut child);
            (counts, early.is_some(), pipe.len())
        });
        thread::sleep(Duration::from_millis(250));
        control.stop();
        let (counts, early, pipe_len) = handle.join().unwrap();
        assert!(counts.written > 0);
        assert!(!counts.broken);
        assert!(!early);
        assert_eq!(pipe_len, counts.written as usize * 16);
    }
    #[test]
    fn pump_branch_keeps_pause_and_resume() {
        let mut child = sleeper();
        let feed = frame_feed();
        let control = Control::default();
        control.begin();
        let statuses = running_status();
        let ctl = control.clone();
        let st = statuses.clone();
        let handle = thread::spawn(move || {
            let mut pipe = Vec::<u8>::new();
            let (counts, _) = pump_branch(0, 30, &feed, &ctl, &st, &mut pipe, &mut child);
            counts.written
        });
        let wait_written = |min: u64| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if statuses.lock().unwrap()[0].frames >= min {
                    return;
                }
                assert!(Instant::now() < deadline, "encoder did not reach {min}");
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait_written(2);
        control.toggle();
        thread::sleep(Duration::from_millis(80));
        let paused_at = statuses.lock().unwrap()[0].frames;
        thread::sleep(Duration::from_millis(150));
        assert_eq!(statuses.lock().unwrap()[0].frames, paused_at);
        control.toggle();
        wait_written(paused_at + 2);
        control.stop();
        let written = handle.join().unwrap();
        assert!(written > paused_at);
    }
    #[test]
    fn pump_branch_stops_promptly_when_encoder_exits_while_paused() {
        let mut child = Command::new("cmd")
            .args(["/C", "exit", "0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let feed = Feed::new();
        feed.publish(1, Arc::new(vec![1u8; 16]));
        let control = Control::default();
        control.begin();
        control.toggle();
        let statuses = Arc::new(Mutex::new(vec![BranchStatus {
            state: BranchState::Running,
            frames: 0,
            duplicated: 0,
            skipped: 0,
        }]));
        let (done, wait) = mpsc::channel();
        let stopper = control.clone();
        let guard = thread::spawn(move || {
            if wait.recv_timeout(Duration::from_millis(1200)).is_err() {
                stopper.stop();
            }
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        while child.try_wait().ok().flatten().is_none() {
            assert!(Instant::now() < deadline, "child did not exit");
            thread::sleep(Duration::from_millis(5));
        }
        let mut pipe = Vec::<u8>::new();
        let started = Instant::now();
        let (counts, early) = pump_branch(0, 30, &feed, &control, &statuses, &mut pipe, &mut child);
        let elapsed = started.elapsed();
        let _ = done.send(());
        guard.join().unwrap();
        assert!(counts.broken);
        assert!(early.is_some());
        assert!(elapsed < Duration::from_millis(200));
    }
}

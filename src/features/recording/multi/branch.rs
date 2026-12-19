use super::run::set_status;
use super::{publish::publish, BranchState, BranchStatus, OutputResult, Shared};
use crate::core::export::OutputPlan;
use crate::features::recording::{Control, Text};
use std::{
    io::{BufRead, BufReader, Write},
    process::Child,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

pub(super) fn branch(
    index: usize,
    output: OutputPlan,
    mut child: Child,
    slot: Shared,
    control: Control,
    statuses: Arc<Mutex<Vec<BranchStatus>>>,
    t: Text,
) -> OutputResult {
    let Some(mut pipe) = child.stdin.take() else {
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
    let mut last: Option<Arc<Vec<u8>>> = None;
    let mut seen = 0u64;
    let mut written = 0u64;
    let mut duplicated = 0u64;
    let mut skipped = 0u64;
    let fps = output.fps.max(1) as f64;
    let catchup = (output.fps.max(1) as u64) * 3;
    let mut broken = false;
    set_status(&statuses, index, |s| s.state = BranchState::Running);
    loop {
        if let Ok(slot) = slot.lock() {
            if slot.seq > seen {
                seen = slot.seq;
                if let Some(frame) = slot.frame.clone() {
                    last = Some(frame);
                }
            }
        }
        let s = control.snapshot();
        let due = (s.elapsed.as_secs_f64() * fps).ceil() as u64;
        let Some(frame) = last.clone() else {
            if s.stopped {
                break;
            }
            thread::sleep(Duration::from_millis(2));
            continue;
        };
        if written == 0 {
            if pipe.write_all(&frame).is_err() {
                broken = true;
                break;
            }
            written = 1;
        }
        while written < due {
            if due - written > catchup && written > 0 {
                skipped += due - written - catchup;
                written = due - catchup;
            }
            if pipe.write_all(&frame).is_err() {
                broken = true;
                break;
            }
            if written > 1 {
                duplicated += 1;
            }
            written += 1;
        }
        set_status(&statuses, index, |s| {
            s.state = if control.snapshot().paused {
                BranchState::Paused
            } else {
                BranchState::Running
            };
            s.frames = written;
            s.duplicated = duplicated;
            s.skipped = skipped;
        });
        if broken || (s.stopped && written >= due) {
            break;
        }
        thread::sleep(Duration::from_millis(if s.paused { 20 } else { 2 }));
    }
    set_status(&statuses, index, |s| s.state = BranchState::Finalizing);
    drop(pipe);
    let deadline = Instant::now() + Duration::from_secs(20);
    let exit = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(30)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(t.timeout.to_owned());
            }
            Err(e) => break Err(e.to_string()),
        }
    };
    let error = log.and_then(|h| h.join().ok()).unwrap_or_default();
    let valid = output_valid(!broken, &exit, written, &output);
    if !valid {
        let detail = if error.is_empty() {
            t.capture_fail.to_owned()
        } else {
            error
        };
        let mut result = failed(output, index, &statuses, detail, true);
        result.frames = written;
        result.duplicated = duplicated;
        result.skipped = skipped;
        return result;
    }
    match publish(&output.temp, &output.final_path) {
        Ok(path) => {
            set_status(&statuses, index, |s| {
                s.state = BranchState::Saved;
                s.frames = written;
            });
            OutputResult {
                output_id: output.output_id,
                path,
                state: BranchState::Saved,
                frames: written,
                duplicated,
                skipped,
                error: None,
                recoverable: false,
            }
        }
        Err(e) => {
            let mut result = failed(output, index, &statuses, e, true);
            result.frames = written;
            result.duplicated = duplicated;
            result.skipped = skipped;
            result
        }
    }
}

fn output_valid(
    ok: bool,
    exit: &Result<std::process::ExitStatus, String>,
    written: u64,
    output: &OutputPlan,
) -> bool {
    ok && exit.as_ref().is_ok_and(|s| s.success())
        && written > 0
        && super::super::verify_video(&output.temp, output.container.ext())
        && super::super::verify_decode(&output.temp)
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
    }
}

use super::feed::{due_frames, frame_delay, Feed};
use super::Control;
use crate::platform::bitmap::Bitmap;
use std::io::Write;
use std::process::Child;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub(super) fn writer(
    feed: Arc<Feed>,
    control: Control,
    mut pipe: impl Write,
    mut child: Child,
    fps: u32,
) -> (u64, bool, Result<bool, String>) {
    let mut last: Option<Arc<Vec<u8>>> = None;
    let mut last_seq = 0u64;
    let mut written = 0u64;
    let mut failed = false;
    let mut early = None;
    let catchup = (fps as u64) * 3;
    'outer: loop {
        if let Ok(Some(status)) = child.try_wait() {
            failed = true;
            early = Some(status);
            control.stop();
            break;
        }
        if let Some(frame) = feed.take_latest() {
            if frame.seq > last_seq {
                last_seq = frame.seq;
                if let Some(old) = last.replace(frame.bytes) {
                    feed.recycle(old);
                }
            }
        }
        let s = control.snapshot();
        let due = due_frames(s.elapsed, fps);
        if s.stopped && written >= due {
            break;
        }
        let Some(frame) = last.clone() else {
            if s.stopped {
                break;
            }
            feed.wait_newer(last_seq, Duration::from_millis(20));
            continue;
        };
        if written < due {
            if !s.paused
                && !s.stopped
                && last_seq < due
                && feed.wait_newer(last_seq, Duration::from_millis(20))
            {
                continue;
            }
            while written < due {
                if let Ok(Some(status)) = child.try_wait() {
                    failed = true;
                    early = Some(status);
                    break;
                }
                if control.snapshot().stopped {
                    break 'outer;
                }
                if due - written > catchup && written > 0 {
                    written = due - catchup;
                }
                if pipe.write_all(&frame).is_err() {
                    failed = true;
                    break;
                }
                if written == 0 {
                    control.mark_ready();
                }
                written += 1;
            }
            if failed {
                control.stop();
                break;
            }
            if control.snapshot().stopped && written >= due {
                break;
            }
            continue;
        }
        if s.paused {
            control.wait_until(Duration::from_millis(100), |s| s.paused && !s.stopped);
        } else {
            let delay = frame_delay(written, fps, s.elapsed);
            control.wait_until(delay, |s| {
                !s.paused && !s.stopped && due_frames(s.elapsed, fps) <= written
            });
        }
    }
    drop(pipe);
    let status = match early {
        Some(status) => Ok(status.success()),
        None => wait_child(&mut child, Duration::from_secs(15)),
    };
    (written, failed, status)
}

pub(super) fn produce(
    control: &Control,
    fps: u32,
    feed: &Feed,
    frame: &mut Bitmap,
    grab: &mut impl FnMut(&mut Bitmap) -> bool,
    skipped: &mut u64,
) -> bool {
    let mut produced = 0u64;
    control.begin();
    loop {
        let s = control.snapshot();
        if s.stopped {
            return false;
        }
        let due = due_frames(s.elapsed, fps);
        if due > produced {
            if !grab(frame) {
                return true;
            }
            *skipped = skipped.saturating_add(due.saturating_sub(produced.saturating_add(1)));
            produced = due;
            feed.publish_bytes(produced, frame.bytes());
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
}

fn wait_child(child: &mut Child, timeout: Duration) -> Result<bool, String> {
    let deadline = Instant::now() + timeout;
    let mut delay = Duration::from_millis(2);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(String::new());
                }
                thread::sleep(delay);
                delay = (delay * 2).min(Duration::from_millis(40));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.to_string());
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    #[test]
    fn writer_stops_promptly_when_encoder_exits_while_paused() {
        let mut child = Command::new("cmd")
            .args(["/C", "exit", "0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let feed = Arc::new(Feed::new());
        feed.publish(1, Arc::new(vec![1u8; 16]));
        let control = Control::default();
        control.begin();
        control.toggle();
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
        let started = Instant::now();
        let (_, failed, _) = writer(feed, control.clone(), Vec::<u8>::new(), child, 30);
        let elapsed = started.elapsed();
        let _ = done.send(());
        guard.join().unwrap();
        assert!(failed);
        assert!(control.snapshot().stopped);
        assert!(elapsed < Duration::from_millis(200));
    }
    #[test]
    fn writer_exits_promptly_when_stopped_with_catchup_backlog() {
        struct SlowPipe;
        impl Write for SlowPipe {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                thread::sleep(Duration::from_millis(25));
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut child = Command::new("cmd")
            .args(["/C", "ping", "-n", "2", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let feed = Arc::new(Feed::new());
        feed.publish_bytes(1, &[1u8; 16]);
        let control = Control::default();
        control.begin();
        let stopper = control.clone();
        let guard = thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            stopper.stop();
        });
        let started = Instant::now();
        writer(feed, control.clone(), SlowPipe, child, 60);
        let elapsed = started.elapsed();
        guard.join().unwrap();
        assert!(
            elapsed < Duration::from_secs(3),
            "writer must not spin after stop (took {elapsed:?})"
        );
    }
}

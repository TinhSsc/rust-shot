use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

pub(super) fn due_frames(elapsed: Duration, fps: u32) -> u64 {
    (elapsed.as_secs_f64() * fps.max(1) as f64).ceil() as u64
}

pub(super) fn frame_delay(produced: u64, fps: u32, elapsed: Duration) -> Duration {
    let threshold = produced as f64 / fps.max(1) as f64;
    Duration::from_secs_f64((threshold - elapsed.as_secs_f64()).max(0.0005))
}

pub(super) struct Frame {
    pub seq: u64,
    pub bytes: Arc<Vec<u8>>,
}
struct State {
    seq: u64,
    frame: Option<Arc<Vec<u8>>>,
    /// Recycled allocations from frames no longer referenced by any writer.
    pool: Vec<Vec<u8>>,
    closed: bool,
    dropped: u64,
}
pub(super) struct Feed {
    state: Mutex<State>,
    wake: Condvar,
}
impl Feed {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(State {
                seq: 0,
                frame: None,
                pool: Vec::new(),
                closed: false,
                dropped: 0,
            }),
            wake: Condvar::new(),
        }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    #[cfg(test)]
    pub(super) fn publish(&self, seq: u64, bytes: Arc<Vec<u8>>) {
        let mut state = self.lock();
        if state.frame.is_some() {
            state.dropped = state.dropped.saturating_add(1);
        }
        state.seq = seq;
        state.frame = Some(bytes);
        drop(state);
        self.wake.notify_all();
    }
    /// Copy `src` into a recycled frame buffer. When all writers have released
    /// the previous frame, its allocation is returned to the pool instead of
    /// being freed — amortizing the per-frame 4K allocation under sustained load.
    pub(super) fn publish_bytes(&self, seq: u64, src: &[u8]) {
        // A full desktop copy must not block every encoder reading the previous frame.
        let mut buf = self
            .lock()
            .pool
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(src.len()));
        buf.clear();
        buf.extend_from_slice(src);
        let mut state = self.lock();
        if let Some(prev) = state.frame.take() {
            state.dropped = state.dropped.saturating_add(1);
            if let Ok(mut buf) = Arc::try_unwrap(prev) {
                if state.pool.len() < 3 {
                    buf.clear();
                    state.pool.push(buf);
                }
            }
        }
        state.seq = seq;
        state.frame = Some(Arc::new(buf));
        drop(state);
        self.wake.notify_all();
    }
    /// Return a writer's retired frame buffer to the pool when no other reader
    /// still holds a reference to it.
    pub(super) fn recycle(&self, bytes: Arc<Vec<u8>>) {
        if let Ok(mut buf) = Arc::try_unwrap(bytes) {
            let mut state = self.lock();
            if state.pool.len() < 3 {
                buf.clear();
                state.pool.push(buf);
            }
        }
    }
    pub(super) fn close(&self) {
        self.lock().closed = true;
        self.wake.notify_all();
    }
    pub(super) fn is_closed(&self) -> bool {
        self.lock().closed
    }
    pub(super) fn take_latest(&self) -> Option<Frame> {
        let mut state = self.lock();
        let bytes = state.frame.take()?;
        Some(Frame {
            seq: state.seq,
            bytes,
        })
    }
    pub(super) fn latest(&self) -> (u64, Option<Arc<Vec<u8>>>) {
        let state = self.lock();
        (state.seq, state.frame.clone())
    }
    pub(super) fn wait_newer(&self, seen: u64, timeout: Duration) -> bool {
        let state = self.lock();
        let (state, _) = self
            .wake
            .wait_timeout_while(state, timeout, |state| !state.closed && state.seq <= seen)
            .unwrap_or_else(|e| e.into_inner());
        state.closed || state.seq > seen
    }
    pub(super) fn dropped(&self) -> u64 {
        self.lock().dropped
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    #[test]
    fn publish_bytes_slow_reader_keeps_original_pixels() {
        let feed = Feed::new();
        feed.publish_bytes(1, &[1, 2]);
        let first = feed.latest().1.unwrap();
        feed.publish_bytes(2, &[3, 4]);
        assert_eq!(first.as_slice(), &[1, 2]);
        assert_eq!(feed.latest().1.unwrap().as_slice(), &[3, 4]);
    }
    #[test]
    fn publish_overwrite_counts_dropped_until_taken() {
        let feed = Feed::new();
        feed.publish(1, Arc::new(vec![1]));
        feed.publish(2, Arc::new(vec![2]));
        assert_eq!(feed.dropped(), 1);
        let frame = feed.take_latest().unwrap();
        assert_eq!(frame.seq, 2);
        assert_eq!(*frame.bytes, vec![2]);
        assert!(feed.take_latest().is_none());
        feed.publish(3, Arc::new(vec![3]));
        assert_eq!(feed.dropped(), 1);
    }
    #[test]
    fn wait_newer_wakes_on_publish_and_close_and_times_out() {
        let feed = Arc::new(Feed::new());
        let start = Instant::now();
        assert!(!feed.wait_newer(0, Duration::from_millis(10)));
        assert!(start.elapsed() >= Duration::from_millis(8));
        let other = feed.clone();
        let handle = std::thread::spawn(move || other.wait_newer(0, Duration::from_secs(2)));
        std::thread::sleep(Duration::from_millis(15));
        feed.publish(1, Arc::new(vec![7]));
        assert!(handle.join().unwrap());
        feed.publish(2, Arc::new(vec![8]));
        assert!(!feed.wait_newer(2, Duration::from_millis(5)));
        feed.close();
        assert!(feed.wait_newer(2, Duration::from_millis(5)));
    }
    #[test]
    fn publish_bytes_reuses_allocation_after_writer_releases_frame() {
        let feed = Feed::new();
        feed.publish_bytes(1, &[1, 2, 3, 4]);
        let first = feed.take_latest().unwrap();
        assert_eq!(first.bytes.as_slice(), &[1, 2, 3, 4]);
        let first_ptr = first.bytes.as_ptr();
        feed.recycle(first.bytes);
        feed.publish_bytes(2, &[9, 8, 7, 6]);
        let second = feed.take_latest().unwrap();
        assert_eq!(second.bytes.as_slice(), &[9, 8, 7, 6]);
        assert_eq!(
            second.bytes.as_ptr(),
            first_ptr,
            "recycled buffer keeps the same allocation"
        );
    }
    #[test]
    fn frame_delay_uses_elapsed_and_frame_threshold() {
        let d = frame_delay(3, 30, Duration::from_millis(90));
        assert!(d <= Duration::from_millis(11) && d >= Duration::from_millis(5));
        assert_eq!(
            frame_delay(1, 30, Duration::from_millis(100)),
            Duration::from_micros(500)
        );
        assert_eq!(due_frames(Duration::from_millis(100), 30), 3);
        assert_eq!(due_frames(Duration::ZERO, 30), 0);
    }
}

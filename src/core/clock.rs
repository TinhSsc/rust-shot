use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Default)]
struct State {
    accumulated: Duration,
    ready: bool,
    since: Option<Instant>,
    paused: bool,
    stopped: bool,
}
impl State {
    fn elapsed(&self, now: Instant) -> Duration {
        self.accumulated
            + self
                .since
                .map(|t| now.saturating_duration_since(t))
                .unwrap_or_default()
    }
    fn freeze(&mut self, now: Instant) {
        self.accumulated = self.elapsed(now);
        self.since = None;
    }
}
#[derive(Clone, Default)]
pub struct Control(Arc<Mutex<State>>);
#[derive(Clone, Copy)]
pub struct Snapshot {
    pub elapsed: Duration,
    pub paused: bool,
    pub stopped: bool,
}
impl Control {
    pub fn mark_ready(&self) {
        self.0.lock().unwrap().ready = true;
    }
    pub fn ready(&self) -> bool {
        self.0.lock().unwrap().ready
    }
    pub fn begin(&self) {
        let mut s = self.0.lock().unwrap();
        if !s.stopped && !s.paused && s.since.is_none() {
            s.since = Some(Instant::now());
        }
    }
    pub fn toggle(&self) {
        let mut s = self.0.lock().unwrap();
        if s.stopped {
            return;
        }
        if s.paused {
            s.since = Some(Instant::now());
        } else {
            s.freeze(Instant::now());
        }
        s.paused = !s.paused;
    }
    pub fn stop(&self) {
        let mut s = self.0.lock().unwrap();
        s.freeze(Instant::now());
        s.stopped = true;
    }
    pub fn snapshot(&self) -> Snapshot {
        let s = self.0.lock().unwrap();
        Snapshot {
            elapsed: s.elapsed(Instant::now()),
            paused: s.paused,
            stopped: s.stopped,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_is_excluded() {
        let c = Control::default();
        c.begin();
        c.toggle();
        let start = c.snapshot().elapsed;
        std::thread::sleep(Duration::from_millis(35));
        assert_eq!(c.snapshot().elapsed, start);
        c.toggle();
        c.toggle();
        c.stop();
        let end = c.snapshot().elapsed;
        c.toggle();
        assert!(c.snapshot().stopped);
        assert_eq!(end, c.snapshot().elapsed);
    }
}

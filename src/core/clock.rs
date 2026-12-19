use std::{
    sync::{Arc, Condvar, Mutex},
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
    fn snapshot(&self, now: Instant) -> Snapshot {
        Snapshot {
            elapsed: self.elapsed(now),
            paused: self.paused,
            stopped: self.stopped,
        }
    }
}
#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}
#[derive(Clone)]
pub struct Control(Arc<Shared>);
impl Default for Control {
    fn default() -> Self {
        Self(Arc::new(Shared::default()))
    }
}
#[derive(Clone, Copy)]
pub struct Snapshot {
    pub elapsed: Duration,
    pub paused: bool,
    pub stopped: bool,
}
impl Control {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn mark_ready(&self) {
        self.lock().ready = true;
        self.0.wake.notify_all();
    }
    pub fn ready(&self) -> bool {
        self.lock().ready
    }
    pub fn begin(&self) {
        let mut s = self.lock();
        if !s.stopped && !s.paused && s.since.is_none() {
            s.since = Some(Instant::now());
        }
        drop(s);
        self.0.wake.notify_all();
    }
    pub fn toggle(&self) {
        let mut s = self.lock();
        if s.stopped {
            return;
        }
        if s.paused {
            s.since = Some(Instant::now());
        } else {
            s.freeze(Instant::now());
        }
        s.paused = !s.paused;
        drop(s);
        self.0.wake.notify_all();
    }
    pub fn stop(&self) {
        let mut s = self.lock();
        if !s.stopped {
            s.freeze(Instant::now());
            s.stopped = true;
        }
        drop(s);
        self.0.wake.notify_all();
    }
    pub fn snapshot(&self) -> Snapshot {
        self.lock().snapshot(Instant::now())
    }
    #[allow(dead_code)]
    pub fn wait_timeout(&self, timeout: Duration) -> Snapshot {
        let state = self.lock();
        let (state, _) = self
            .0
            .wake
            .wait_timeout(state, timeout)
            .unwrap_or_else(|e| e.into_inner());
        state.snapshot(Instant::now())
    }
    pub fn wait_until(
        &self,
        timeout: Duration,
        mut keep_waiting: impl FnMut(&Snapshot) -> bool,
    ) -> Snapshot {
        let deadline = Instant::now() + timeout;
        let mut state = self.lock();
        loop {
            let snap = state.snapshot(Instant::now());
            if !keep_waiting(&snap) {
                return snap;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return snap;
            }
            let (guard, _) = self
                .0
                .wake
                .wait_timeout(state, remaining)
                .unwrap_or_else(|e| e.into_inner());
            state = guard;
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
    #[test]
    fn stop_wakes_waiters_without_polling() {
        let c = Control::default();
        c.begin();
        let waiter = c.clone();
        let started = Instant::now();
        let handle = std::thread::spawn(move || {
            let snap = waiter.wait_timeout(Duration::from_secs(5));
            (snap.stopped, started.elapsed())
        });
        std::thread::sleep(Duration::from_millis(25));
        c.stop();
        let (stopped, elapsed) = handle.join().unwrap();
        assert!(stopped);
        assert!(elapsed < Duration::from_millis(500));
    }
    #[test]
    fn pause_wakes_waiter_to_keep_schedule_responsive() {
        let c = Control::default();
        c.begin();
        let waiter = c.clone();
        let handle = std::thread::spawn(move || waiter.wait_timeout(Duration::from_secs(5)));
        std::thread::sleep(Duration::from_millis(20));
        c.toggle();
        assert!(handle.join().unwrap().paused);
    }
    #[test]
    fn wait_until_skips_sleep_when_state_already_changed() {
        let c = Control::default();
        c.begin();
        let started = Instant::now();
        let snap = c.wait_until(Duration::from_secs(5), |s| s.paused && !s.stopped);
        assert!(!snap.paused);
        assert!(started.elapsed() < Duration::from_millis(50));
        c.toggle();
        c.toggle();
        let started = Instant::now();
        let snap = c.wait_until(Duration::from_secs(5), |s| s.paused && !s.stopped);
        assert!(!snap.paused);
        assert!(started.elapsed() < Duration::from_millis(50));
    }
    #[test]
    fn wait_until_wakes_on_unpause_and_stop() {
        let c = Control::default();
        c.begin();
        c.toggle();
        let waiter = c.clone();
        let handle = std::thread::spawn(move || {
            let started = Instant::now();
            let snap = waiter.wait_until(Duration::from_secs(5), |s| s.paused && !s.stopped);
            (snap, started.elapsed())
        });
        std::thread::sleep(Duration::from_millis(20));
        c.toggle();
        let (snap, elapsed) = handle.join().unwrap();
        assert!(!snap.paused);
        assert!(elapsed < Duration::from_millis(500));
        c.toggle();
        let waiter = c.clone();
        let handle = std::thread::spawn(move || {
            let started = Instant::now();
            let snap = waiter.wait_until(Duration::from_secs(5), |s| s.paused && !s.stopped);
            (snap, started.elapsed())
        });
        std::thread::sleep(Duration::from_millis(20));
        c.stop();
        let (snap, elapsed) = handle.join().unwrap();
        assert!(snap.stopped);
        assert!(elapsed < Duration::from_millis(500));
    }
}

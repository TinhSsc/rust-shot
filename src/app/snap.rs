use super::feedback::Feedback;
use super::region::Region;
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

impl Feedback {
    pub fn invalidate_snap(&mut self) {
        self.snap_generation = self.snap_generation.wrapping_add(1);
        self.snap_receiver = None;
        self.snap_scanned = None;
        self.edges.clear();
    }
    pub fn poll_snap(&mut self) {
        let Some(receiver) = &self.snap_receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok((generation, edges)) => {
                if generation == self.snap_generation {
                    self.edges = edges;
                    self.snap_scanned = Some(Instant::now());
                }
                self.snap_receiver = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.snap_receiver = None;
            }
        }
    }
    pub fn request_snap_scan_with(&mut self, scan: impl FnOnce() -> Vec<Region> + Send + 'static) {
        self.snap_generation = self.snap_generation.wrapping_add(1);
        let generation = self.snap_generation;
        let (tx, rx) = mpsc::channel();
        self.snap_receiver = Some(rx);
        self.snap_scanned = None;
        std::thread::spawn(move || {
            let edges = scan();
            let _ = tx.send((generation, edges));
        });
    }
    pub fn tick_snap(&mut self, active: bool) {
        if !active {
            if !self.edges.is_empty() || self.snap_receiver.is_some() || self.snap_scanned.is_some()
            {
                self.invalidate_snap();
            }
            return;
        }
        self.poll_snap();
        let now = Instant::now();
        let stale = self
            .snap_scanned
            .is_none_or(|at| now.saturating_duration_since(at) >= Duration::from_millis(1500));
        if self.snap_receiver.is_none() && stale {
            self.request_snap_scan_with(|| {
                crate::platform::overlay::windows()
                    .into_iter()
                    .map(|(_, r)| r)
                    .collect()
            });
        }
    }
}

#[test]
fn snap_stale_scan_result_is_discarded() {
    let mut f = Feedback::default();
    let (tx, rx) = mpsc::channel();
    f.snap_generation = 2;
    f.snap_receiver = Some(rx);
    tx.send((
        1,
        vec![Region {
            x: 1,
            y: 2,
            w: 30,
            h: 40,
        }],
    ))
    .unwrap();
    f.poll_snap();
    assert!(f.edges.is_empty());
    assert!(f.snap_receiver.is_none());
    let (tx, rx) = mpsc::channel();
    f.snap_generation = 3;
    f.snap_receiver = Some(rx);
    tx.send((
        3,
        vec![Region {
            x: 5,
            y: 6,
            w: 70,
            h: 80,
        }],
    ))
    .unwrap();
    f.poll_snap();
    assert_eq!(
        f.edges,
        vec![Region {
            x: 5,
            y: 6,
            w: 70,
            h: 80
        }]
    );
    assert!(f.snap_scanned.is_some());
}

#[test]
fn snap_invalidate_drops_inflight_and_newer_generation_wins() {
    let mut f = Feedback::default();
    let (old_go, old_wait) = mpsc::channel::<()>();
    f.request_snap_scan_with(move || {
        let _ = old_wait.recv();
        vec![Region {
            x: 1,
            y: 1,
            w: 10,
            h: 10,
        }]
    });
    f.invalidate_snap();
    f.request_snap_scan_with(|| {
        vec![Region {
            x: 9,
            y: 9,
            w: 20,
            h: 20,
        }]
    });
    let start = Instant::now();
    while f.edges.is_empty() {
        f.poll_snap();
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "fresh scan timed out"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let _ = old_go.send(());
    std::thread::sleep(Duration::from_millis(20));
    f.poll_snap();
    assert_eq!(
        f.edges,
        vec![Region {
            x: 9,
            y: 9,
            w: 20,
            h: 20
        }]
    );
}

#[test]
fn snap_scan_is_spawned_in_background_without_blocking_caller() {
    let mut f = Feedback::default();
    let start = Instant::now();
    f.request_snap_scan_with(|| {
        std::thread::sleep(Duration::from_millis(120));
        vec![Region {
            x: 3,
            y: 4,
            w: 50,
            h: 60,
        }]
    });
    assert!(start.elapsed() < Duration::from_millis(60));
    while f.edges.is_empty() {
        f.poll_snap();
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "background scan timed out"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        f.edges,
        vec![Region {
            x: 3,
            y: 4,
            w: 50,
            h: 60
        }]
    );
}

#[test]
fn snap_tick_inactive_clears_cache_and_pending_scan() {
    let mut f = Feedback::default();
    f.edges = vec![Region {
        x: 1,
        y: 1,
        w: 5,
        h: 5,
    }];
    f.snap_scanned = Some(Instant::now());
    f.tick_snap(false);
    assert!(f.edges.is_empty());
    assert!(f.snap_receiver.is_none());
    assert!(f.snap_scanned.is_none());
}

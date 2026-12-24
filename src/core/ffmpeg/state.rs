use super::install;
use super::resolve::{self, Info, Pair, Source};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Network,
    Timeout,
    TooLarge,
    Cancelled,
    Io,
    Checksum,
    Archive,
    Incompatible,
    Missing,
    Busy,
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::TooLarge => "too-large",
            Self::Cancelled => "cancelled",
            Self::Io => "io",
            Self::Checksum => "checksum",
            Self::Archive => "archive",
            Self::Incompatible => "incompatible",
            Self::Missing => "missing",
            Self::Busy => "busy",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Checking,
    /// Downloading the archive; `done` is cumulative bytes of the whole file,
    /// `resumed` tells whether bytes from a previous attempt were reused.
    Downloading {
        done: u64,
        total: Option<u64>,
        resumed: bool,
    },
    /// Download finished (100%); verifying SHA-256 before installing.
    Verifying,
    /// Download already finished; extracting/copying the binaries.
    Installing {
        files_done: usize,
        files_total: usize,
    },
    Ready,
    /// Stopped for a concrete reason; `resume` is the number of bytes kept on
    /// disk for the next attempt (or `SIZE` when the archive is already complete).
    Failed {
        error: Error,
        resume: Option<u64>,
    },
}

pub(super) struct Inner {
    pub(super) state: State,
    pub(super) pair: Option<Pair>,
    pub(super) source: Option<Source>,
    pub(super) custom: Option<PathBuf>,
    pub(super) users: usize,
    cancel: Arc<AtomicBool>,
    running: bool,
}

static INNER: OnceLock<(Mutex<Inner>, Condvar)> = OnceLock::new();

fn inner() -> &'static (Mutex<Inner>, Condvar) {
    INNER.get_or_init(|| {
        (
            Mutex::new(Inner {
                state: State::Checking,
                pair: None,
                source: None,
                custom: None,
                users: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                running: false,
            }),
            Condvar::new(),
        )
    })
}

fn lock() -> std::sync::MutexGuard<'static, Inner> {
    inner().0.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn state() -> State {
    lock().state.clone()
}

pub fn ready() -> bool {
    matches!(lock().state, State::Ready)
}

/// Where the active pair came from and its absolute paths.
pub fn info() -> Option<Info> {
    let g = lock();
    let pair = g.pair.as_ref()?;
    let source = g.source?;
    let dir = pair.ffmpeg.parent()?.to_path_buf();
    Some(Info { source, dir })
}

pub fn custom_path() -> Option<PathBuf> {
    lock().custom.clone()
}

/// Keeps the pair alive while a job uses it. Replacement waits for the last guard.
pub struct Guard {
    pair: Pair,
}

impl Guard {
    pub fn command(&self) -> Command {
        resolve::hidden(Command::new(&self.pair.ffmpeg))
    }
    pub fn probe_command(&self) -> Command {
        resolve::hidden(Command::new(&self.pair.ffprobe))
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let (m, cv) = inner();
        if let Ok(mut g) = m.lock() {
            g.users = g.users.saturating_sub(1);
            if g.users == 0 {
                cv.notify_all();
            }
        }
    }
}

/// Returns a guard for the verified pair, waiting while it is being prepared.
pub fn acquire(timeout: Duration) -> Option<Guard> {
    let deadline = Instant::now() + timeout;
    let (m, cv) = inner();
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if matches!(g.state, State::Ready) {
            let pair = g.pair.clone()?;
            g.users += 1;
            return Some(Guard { pair });
        }
        if matches!(g.state, State::Failed { .. }) {
            return None;
        }
        if !g.running && matches!(g.state, State::Checking) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            let custom = g.custom.clone();
            drop(g);
            if let Some((pair, source)) = resolve::resolve(custom.as_deref()) {
                let mut g2 = m.lock().unwrap_or_else(|e| e.into_inner());
                if matches!(g2.state, State::Checking) {
                    g2.pair = Some(pair);
                    g2.source = Some(source);
                    g2.state = State::Ready;
                    cv.notify_all();
                }
                g = g2;
                continue;
            }
            let mut g2 = m.lock().unwrap_or_else(|e| e.into_inner());
            if !g2.running && matches!(g2.state, State::Checking) {
                g2.running = true;
                g2.cancel = Arc::new(AtomicBool::new(false));
                let cancel = g2.cancel.clone();
                drop(g2);
                std::thread::spawn(move || run_prepare(cancel));
                g = m.lock().unwrap_or_else(|e| e.into_inner());
            } else {
                g = g2;
            }
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        let (ng, _) = cv.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner());
        g = ng;
    }
}

/// Starts preparation in the background. Safe to call repeatedly.
pub fn prepare() {
    let (m, _) = inner();
    let cancel = {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if g.running || matches!(g.state, State::Ready) {
            return;
        }
        g.running = true;
        g.state = State::Checking;
        g.cancel = Arc::new(AtomicBool::new(false));
        g.cancel.clone()
    };
    std::thread::spawn(move || run_prepare(cancel));
}

/// Forces a fresh preparation pass (used after removing or re-pointing FFmpeg).
fn restart() {
    let (m, _) = inner();
    let cancel = {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if g.running {
            return;
        }
        g.running = true;
        g.state = State::Checking;
        g.pair = None;
        g.source = None;
        g.cancel = Arc::new(AtomicBool::new(false));
        g.cancel.clone()
    };
    std::thread::spawn(move || run_prepare(cancel));
}

fn run_prepare(cancel: Arc<AtomicBool>) {
    let (m, cv) = inner();
    let custom = lock().custom.clone();
    if let Some((pair, source)) = resolve::resolve(custom.as_deref()) {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        g.pair = Some(pair);
        g.source = Some(source);
        g.state = State::Ready;
        g.running = false;
        cv.notify_all();
        crate::logging::event("FFMPEG", &format!("ready source={source:?}"));
        return;
    }
    set_state(State::Downloading {
        done: 0,
        total: Some(super::SIZE),
        resumed: false,
    });
    let result = install::install(&cancel);
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    g.running = false;
    match result {
        Ok(pair) => {
            g.pair = Some(pair);
            g.source = Some(Source::Installed);
            g.state = State::Ready;
            crate::logging::event("FFMPEG", "ready source=Installed");
        }
        Err(Error::Cancelled) => g.state = State::Checking,
        Err(e) => {
            let resume = install::pending_download();
            crate::logging::event(
                "FFMPEG",
                &format!("failed code={} resume={:?}", e.code(), resume),
            );
            g.state = State::Failed { error: e, resume };
        }
    }
    cv.notify_all();
}

pub(super) fn set_state(state: State) {
    let (m, _) = inner();
    m.lock().unwrap_or_else(|e| e.into_inner()).state = state;
}

/// Cancels an in-flight download and waits briefly for the worker to stop.
pub fn shutdown(timeout: Duration) {
    let (m, cv) = inner();
    let deadline = Instant::now() + timeout;
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    g.cancel.store(true, Ordering::Release);
    while g.running {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let (ng, _) = cv.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner());
        g = ng;
    }
}

/// Resolves the pair synchronously and marks it ready; used by `--ffmpeg-check`.
pub fn selftest() -> Result<PathBuf, Error> {
    if let Some((pair, source)) = resolve::resolve(None) {
        let mut g = lock();
        g.pair = Some(pair.clone());
        g.source = Some(source);
        g.state = State::Ready;
        return Ok(pair.ffmpeg);
    }
    Err(Error::Missing)
}

/// Verifies and adopts a user-supplied FFmpeg directory or ffmpeg.exe path.
pub fn set_custom(input: &Path) -> Result<Info, Error> {
    let pair = resolve::pair_from_input(input).ok_or(Error::Incompatible)?;
    let dir = pair.ffmpeg.parent().ok_or(Error::Missing)?.to_path_buf();
    let mut g = lock();
    g.custom = Some(dir.clone());
    g.pair = Some(pair.clone());
    g.source = Some(Source::Custom);
    g.state = State::Ready;
    Ok(Info {
        source: Source::Custom,
        dir,
    })
}

/// Drops the user-supplied path and re-resolves from the standard order.
pub fn clear_custom() {
    lock().custom = None;
    restart();
}

/// Re-resolves without downloading: used after removing the installed copy.
fn resolve_now() {
    let (m, cv) = inner();
    let custom = lock().custom.clone();
    let found = resolve::resolve(custom.as_deref());
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    match found {
        Some((pair, source)) => {
            g.pair = Some(pair);
            g.source = Some(source);
            g.state = State::Ready;
        }
        None => {
            g.pair = None;
            g.source = None;
            g.state = State::Failed {
                error: Error::Missing,
                resume: install::pending_download(),
            };
        }
    }
    cv.notify_all();
}

/// Removes the copy Rust Shot installed itself. Refuses while FFmpeg is in use.
pub fn remove_installed() -> Result<(), Error> {
    {
        let g = lock();
        if g.users > 0 || g.running {
            return Err(Error::Busy);
        }
    }
    install::remove_installed()?;
    resolve_now();
    Ok(())
}

/// Removes the installed copy (if any) and downloads it again.
pub fn reinstall() -> Result<(), Error> {
    {
        let g = lock();
        if g.users > 0 || g.running {
            return Err(Error::Busy);
        }
    }
    install::remove_installed()?;
    restart();
    Ok(())
}

#[cfg(test)]
pub(super) fn test_reset() {
    let mut g = lock();
    g.state = State::Checking;
    g.pair = None;
    g.source = None;
    g.custom = None;
    g.users = 0;
    g.running = false;
}

#[cfg(test)]
pub(super) fn lock_for_test() -> std::sync::MutexGuard<'static, Inner> {
    lock()
}

#[cfg(test)]
pub(super) fn users() -> usize {
    lock().users
}

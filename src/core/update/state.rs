use super::channels::{channel_for_package, ChannelKind};
use std::fmt;
use std::time::{Duration, Instant};

pub const CHECK_INTERVAL: Duration = Duration::from_secs(8 * 60 * 60);
pub const STARTUP_DELAY: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version4(pub [u16; 4]);

impl Version4 {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut values = [0u16; 4];
        for slot in &mut values {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            *slot = part.parse().ok()?;
        }
        if parts.next().is_some() {
            return None;
        }
        Some(Self(values))
    }
}

impl fmt::Display for Version4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}.{}", self.0[0], self.0[1], self.0[2], self.0[3])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageIdentity {
    pub name: String,
    pub version: Version4,
    pub architecture: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateError {
    Network,
    Timeout,
    TooLarge,
    InvalidFeed,
    WrongIdentity,
    UnsupportedUrl,
}

impl UpdateError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::TooLarge => "too-large",
            Self::InvalidFeed => "invalid-feed",
            Self::WrongIdentity => "wrong-identity",
            Self::UnsupportedUrl => "unsupported-url",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    UpToDate,
    Available(Version4),
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Unavailable,
    Idle,
    Checking,
    UpToDate,
    Available(Version4),
    Failed(UpdateError),
}

impl UpdateStatus {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::Idle => "idle",
            Self::Checking => "checking",
            Self::UpToDate => "up-to-date",
            Self::Available(_) => "available",
            Self::Failed(error) => error.code(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UpdateUi {
    pub channel: Option<ChannelKind>,
    pub installed: Option<PackageIdentity>,
    pub status: UpdateStatus,
    pub next_due: Option<Instant>,
    pub last_checked: Option<chrono::DateTime<chrono::Local>>,
    pub pending_install: bool,
    pub install_failed: bool,
}

impl UpdateUi {
    pub fn detect(installed: Option<PackageIdentity>) -> Self {
        let channel = installed
            .as_ref()
            .and_then(|pkg| channel_for_package(&pkg.name));
        Self {
            status: if channel.is_some() {
                UpdateStatus::Idle
            } else {
                UpdateStatus::Unavailable
            },
            next_due: channel.map(|_| Instant::now() + STARTUP_DELAY),
            last_checked: None,
            channel,
            installed,
            pending_install: false,
            install_failed: false,
        }
    }

    pub fn version_label(&self) -> String {
        self.installed
            .as_ref()
            .map(|pkg| pkg.version.to_string())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
    }

    pub fn has_update(&self) -> bool {
        matches!(self.status, UpdateStatus::Available(_))
    }

    pub fn available_version(&self) -> Option<Version4> {
        match self.status {
            UpdateStatus::Available(version) => Some(version),
            _ => None,
        }
    }

    pub fn feed_url(&self) -> &'static str {
        self.channel.unwrap_or(ChannelKind::Beta).feed_url()
    }

    pub fn due(&self, now: Instant) -> bool {
        self.channel.is_some()
            && !matches!(self.status, UpdateStatus::Checking)
            && self.next_due.is_none_or(|due| now >= due)
    }

    pub fn begin_check(&mut self) {
        self.status = UpdateStatus::Checking;
    }

    pub fn finish(&mut self, result: Result<CheckResult, UpdateError>, now: Instant) {
        self.last_checked = Some(chrono::Local::now());
        self.status = match result {
            Ok(CheckResult::UpToDate) => UpdateStatus::UpToDate,
            Ok(CheckResult::Available(version)) => UpdateStatus::Available(version),
            Err(error) => UpdateStatus::Failed(error),
        };
        self.next_due = Some(now + CHECK_INTERVAL);
    }

    pub fn queue_install(&mut self, busy: bool) -> bool {
        self.install_failed = false;
        if busy {
            self.pending_install = true;
            false
        } else {
            self.pending_install = false;
            true
        }
    }

    pub fn take_pending_install(&mut self, busy: bool) -> bool {
        if busy || !self.pending_install {
            return false;
        }
        self.pending_install = false;
        true
    }

    pub fn note_install_failed(&mut self, failed: bool) {
        self.install_failed = failed;
    }
}

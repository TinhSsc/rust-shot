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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Distribution {
    #[default]
    Msix,
    Setup,
    Portable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledUpdate {
    pub distribution: Distribution,
    pub channel: Option<ChannelKind>,
    pub version_label: String,
    pub package: Option<PackageIdentity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateError {
    Network,
    Timeout,
    TooLarge,
    InvalidFeed,
    WrongIdentity,
    UnsupportedUrl,
    NotInstalled,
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
            Self::NotInstalled => "not-installed",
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
    pub distribution: Distribution,
    pub channel: Option<ChannelKind>,
    pub installed: Option<PackageIdentity>,
    pub status: UpdateStatus,
    pub next_due: Option<Instant>,
    pub last_checked: Option<chrono::DateTime<chrono::Local>>,
    pub last_success: Option<chrono::DateTime<chrono::Local>>,
    pub busy: bool,
    pub installing: bool,
    pub install_failed: bool,
    pub notified_version: Option<Version4>,
    pub version_text: Option<String>,
    pub available_text: Option<String>,
    pub download_url: Option<String>,
    pub release_url: Option<String>,
}

impl UpdateUi {
    #[cfg(test)]
    pub fn detect(installed: Option<PackageIdentity>) -> Self {
        let channel = installed
            .as_ref()
            .and_then(|pkg| channel_for_package(&pkg.name));
        let version_label = installed
            .as_ref()
            .map(|pkg| pkg.version.to_string())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
        Self::from_identity(InstalledUpdate {
            distribution: Distribution::Msix,
            channel,
            version_label,
            package: installed,
        })
    }

    pub fn from_identity(identity: InstalledUpdate) -> Self {
        let status = if identity.channel.is_some() {
            UpdateStatus::Idle
        } else {
            UpdateStatus::Unavailable
        };
        Self {
            distribution: identity.distribution,
            status,
            next_due: identity.channel.map(|_| Instant::now() + STARTUP_DELAY),
            last_checked: None,
            last_success: None,
            channel: identity.channel,
            installed: identity.package,
            busy: false,
            installing: false,
            install_failed: false,
            notified_version: None,
            version_text: Some(identity.version_label),
            available_text: None,
            download_url: None,
            release_url: None,
        }
    }

    pub fn version_label(&self) -> String {
        if let Some(label) = &self.version_text {
            return label.clone();
        }
        self.installed
            .as_ref()
            .map(|pkg| pkg.version.to_string())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
    }

    pub fn available_label(&self) -> Option<String> {
        self.available_text
            .clone()
            .or_else(|| self.available_version().map(|version| version.to_string()))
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
        self.available_text = None;
        self.download_url = None;
        self.release_url = None;
        self.install_failed = false;
    }

    pub fn finish(&mut self, result: Result<CheckResult, UpdateError>, now: Instant) {
        let at = chrono::Local::now();
        self.last_checked = Some(at);
        match result {
            Ok(CheckResult::UpToDate) => {
                self.last_success = Some(at);
                self.status = UpdateStatus::UpToDate;
                self.available_text = None;
                self.download_url = None;
                self.release_url = None;
            }
            Ok(CheckResult::Available(version)) => {
                self.last_success = Some(at);
                self.status = UpdateStatus::Available(version);
            }
            Err(error) => {
                self.status = UpdateStatus::Failed(error);
                self.available_text = None;
                self.download_url = None;
                self.release_url = None;
            }
        }
        self.next_due = Some(now + CHECK_INTERVAL);
    }

    pub fn install_ready(&self) -> bool {
        !self.busy && !self.installing
    }

    pub fn note_install_failed(&mut self, failed: bool) {
        self.install_failed = failed;
    }

    pub fn mark_notified(&mut self, version: Version4) -> bool {
        if self.notified_version == Some(version) {
            return false;
        }
        self.notified_version = Some(version);
        true
    }
}

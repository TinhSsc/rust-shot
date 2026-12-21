use crate::core::update::{
    channel_for_package, ChannelKind, Distribution, InstalledUpdate, UpdateUi, Version4,
};
use crate::settings::preferences::LastRunVersion;
use semver::Version;

pub fn detect_installed() -> InstalledUpdate {
    if let Some(package) = crate::platform::package::current() {
        let channel = channel_for_package(&package.name);
        return InstalledUpdate {
            distribution: Distribution::Msix,
            channel,
            version_label: package.version.to_string(),
            package: Some(package),
        };
    }
    if let Ok(manager) = velopack::UpdateManager::new(velopack::sources::NoneSource {}, None, None)
    {
        let label = manager.get_current_version_as_string();
        let distribution = if manager.get_is_portable() {
            Distribution::Portable
        } else {
            Distribution::Setup
        };
        let channel = channel_for_version(&label, crate::logging::build_id());
        return InstalledUpdate {
            distribution,
            channel: Some(channel),
            version_label: label,
            package: None,
        };
    }
    let label = fallback_version(crate::logging::build_id());
    let channel = channel_for_version(&label, crate::logging::build_id());
    InstalledUpdate {
        distribution: Distribution::Portable,
        channel: Some(channel),
        version_label: label,
        package: None,
    }
}

pub fn distribution() -> Distribution {
    detect_installed().distribution
}

pub fn fallback_version(build: &str) -> String {
    if let Some(rest) = build.strip_prefix("beta-") {
        let number = rest.split('-').next().unwrap_or_default();
        if let Ok(number) = number.parse::<u64>() {
            let label = format!("{}-beta.{number}", env!("CARGO_PKG_VERSION"));
            if Version::parse(&label).is_ok() {
                return label;
            }
        }
    }
    if let Some(rest) = build.strip_prefix("tag-") {
        let rest = rest.strip_prefix('v').unwrap_or(rest);
        let version = rest.rsplit_once('-').map_or(rest, |(version, _)| version);
        if Version::parse(version).is_ok() {
            return version.to_owned();
        }
    }
    env!("CARGO_PKG_VERSION").to_owned()
}

pub fn channel_for_version(label: &str, build: &str) -> ChannelKind {
    if build.starts_with("beta-") {
        return ChannelKind::Beta;
    }
    if build.starts_with("tag-") {
        return ChannelKind::Tag;
    }
    match Version::parse(label) {
        Ok(version) if version.pre.is_empty() => ChannelKind::Tag,
        _ => ChannelKind::Beta,
    }
}

pub fn version_key(label: &str) -> Option<Version4> {
    let version = Version::parse(label).ok()?;
    let revision = version
        .pre
        .as_str()
        .strip_prefix("beta.")
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(0);
    Some(Version4([
        version.major as u16,
        version.minor as u16,
        version.patch as u16,
        revision,
    ]))
}

pub fn is_upgrade(distribution: Distribution, previous: &str, current: &str) -> bool {
    match distribution {
        Distribution::Msix => match (Version4::parse(previous), Version4::parse(current)) {
            (Some(previous), Some(current)) => current > previous,
            _ => false,
        },
        Distribution::Setup | Distribution::Portable => {
            match (Version::parse(previous), Version::parse(current)) {
                (Ok(previous), Ok(current)) => current > previous,
                _ => false,
            }
        }
    }
}

pub fn note_startup_version(last: &mut LastRunVersion, update: &UpdateUi) -> bool {
    let slot = match update.distribution {
        Distribution::Msix => &mut last.msix,
        Distribution::Setup => &mut last.setup,
        Distribution::Portable => &mut last.portable,
    };
    let current = update.version_label();
    let upgraded = slot
        .as_deref()
        .is_some_and(|previous| is_upgrade(update.distribution, previous, &current));
    *slot = Some(current);
    upgraded
}

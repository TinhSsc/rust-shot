use super::identity::version_key;
use super::pages::{self, PagesFeed};
use crate::core::update::{ChannelKind, UpdateError, Version4};

pub struct PortableAvailable {
    pub key: Version4,
    pub label: String,
}

pub struct PortableCheck {
    pub available: Option<PortableAvailable>,
    pub download_url: Option<String>,
    pub release_url: Option<String>,
}

pub(super) fn evaluate(
    feed: &PagesFeed,
    current_label: &str,
) -> Result<PortableCheck, UpdateError> {
    let (_, remote) = feed.latest_full().ok_or(UpdateError::InvalidFeed)?;
    let current = semver::Version::parse(current_label).ok();
    let available = current.filter(|current| remote > *current).map(|_| {
        let label = remote.to_string();
        PortableAvailable {
            key: version_key(&label).unwrap_or_default(),
            label,
        }
    });
    Ok(PortableCheck {
        available,
        download_url: feed.portable_url.clone(),
        release_url: feed.release_url.clone(),
    })
}

pub fn check(channel: ChannelKind, current_label: &str) -> Result<PortableCheck, UpdateError> {
    let feed = pages::fetch(channel)?;
    evaluate(&feed, current_label)
}

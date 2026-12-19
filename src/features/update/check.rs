use super::{feed, http};
use crate::core::update::{
    channel_for_package, ChannelKind, CheckResult, PackageIdentity, UpdateError,
};
use std::time::Duration;

pub const MAX_FEED_BYTES: usize = 128 * 1024;
pub const FETCH_TIMEOUT_MS: i32 = 5_000;
pub const FETCH_TOTAL_TIMEOUT: Duration = Duration::from_secs(15);

pub fn evaluate_feed(
    xml: &[u8],
    pkg: &PackageIdentity,
    channel: ChannelKind,
) -> Result<CheckResult, UpdateError> {
    if pkg.name != channel.package_name()
        || pkg.architecture != channel.architecture()
        || channel_for_package(&pkg.name) != Some(channel)
    {
        return Err(UpdateError::WrongIdentity);
    }
    let parsed = feed::parse(xml)?;
    if parsed.name != channel.package_name()
        || parsed.publisher != channel.publisher()
        || parsed.architecture != channel.architecture()
    {
        return Err(UpdateError::WrongIdentity);
    }
    if parsed.version > pkg.version {
        Ok(CheckResult::Available(parsed.version))
    } else {
        Ok(CheckResult::UpToDate)
    }
}

pub fn check(pkg: &PackageIdentity, channel: ChannelKind) -> Result<CheckResult, UpdateError> {
    let bytes = http::get(
        channel.feed_url(),
        MAX_FEED_BYTES,
        FETCH_TIMEOUT_MS,
        FETCH_TOTAL_TIMEOUT,
    )?;
    evaluate_feed(&bytes, pkg, channel)
}

use super::identity::version_key;
use super::pages::PagesSource;
use crate::core::update::{ChannelKind, UpdateError, Version4};
use velopack::{UpdateCheck, UpdateInfo, UpdateManager};

pub struct SetupAvailable {
    pub key: Version4,
    pub label: String,
    pub info: UpdateInfo,
}

pub struct SetupCheck {
    pub available: Option<SetupAvailable>,
}

pub struct PendingUpdate {
    pub info: UpdateInfo,
    pub downloaded: bool,
}

fn manager(channel: ChannelKind) -> Result<UpdateManager, UpdateError> {
    let source = PagesSource::new(channel.velopack_base_url());
    UpdateManager::new(source, None, None).map_err(map_error)
}

pub(super) fn map_error(error: velopack::Error) -> UpdateError {
    match error {
        velopack::Error::Network(_) => UpdateError::Network,
        velopack::Error::NotInstalled(_) => UpdateError::NotInstalled,
        velopack::Error::Json(_) | velopack::Error::Semver(_) => UpdateError::InvalidFeed,
        velopack::Error::Other(code) => match code.as_str() {
            "network" => UpdateError::Network,
            "timeout" => UpdateError::Timeout,
            "too-large" => UpdateError::TooLarge,
            "invalid-feed" => UpdateError::InvalidFeed,
            "wrong-identity" => UpdateError::WrongIdentity,
            "unsupported-url" => UpdateError::UnsupportedUrl,
            "not-installed" => UpdateError::NotInstalled,
            _ => UpdateError::InvalidFeed,
        },
        _ => UpdateError::InvalidFeed,
    }
}

pub fn check(channel: ChannelKind) -> Result<SetupCheck, UpdateError> {
    let manager = manager(channel)?;
    match manager.check_for_updates().map_err(map_error)? {
        UpdateCheck::UpdateAvailable(info) => {
            let label = info.TargetFullRelease.Version.clone();
            let key = version_key(&label).ok_or(UpdateError::InvalidFeed)?;
            Ok(SetupCheck {
                available: Some(SetupAvailable {
                    key,
                    label,
                    info: *info,
                }),
            })
        }
        UpdateCheck::NoUpdateAvailable => Ok(SetupCheck { available: None }),
        UpdateCheck::RemoteIsEmpty => Err(UpdateError::InvalidFeed),
    }
}

pub fn download(channel: ChannelKind, info: &UpdateInfo) -> Result<(), UpdateError> {
    let manager = manager(channel)?;
    manager.download_updates(info, None).map_err(map_error)
}

pub fn apply(channel: ChannelKind, info: &UpdateInfo) -> Result<(), UpdateError> {
    let manager = manager(channel)?;
    manager
        .wait_exit_then_apply_updates(&info.TargetFullRelease, true, false, Vec::<String>::new())
        .map_err(map_error)
}

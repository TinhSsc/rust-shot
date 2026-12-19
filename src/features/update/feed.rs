use super::check::MAX_FEED_BYTES;
use crate::core::update::{UpdateError, Version4};

pub struct FeedPackage {
    pub name: String,
    pub publisher: String,
    pub version: Version4,
    pub architecture: String,
}

fn has_dtd(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY")
}

pub fn parse(bytes: &[u8]) -> Result<FeedPackage, UpdateError> {
    if bytes.len() > MAX_FEED_BYTES {
        return Err(UpdateError::TooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| UpdateError::InvalidFeed)?;
    if has_dtd(text) {
        return Err(UpdateError::InvalidFeed);
    }
    let doc = roxmltree::Document::parse(text).map_err(|_| UpdateError::InvalidFeed)?;
    let root = doc.root_element();
    if root.tag_name().name() != "AppInstaller" {
        return Err(UpdateError::InvalidFeed);
    }
    let mut packages = doc
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "MainPackage");
    let main = packages.next().ok_or(UpdateError::InvalidFeed)?;
    if packages.next().is_some() {
        return Err(UpdateError::InvalidFeed);
    }
    let attr = |name: &str| {
        main.attribute(name)
            .map(str::to_owned)
            .filter(|value| !value.trim().is_empty())
            .ok_or(UpdateError::InvalidFeed)
    };
    let name = attr("Name")?;
    let publisher = attr("Publisher")?;
    let version = Version4::parse(&attr("Version")?).ok_or(UpdateError::InvalidFeed)?;
    let architecture = attr("ProcessorArchitecture")?.to_ascii_lowercase();
    let uri = attr("Uri")?;
    if !uri.starts_with("https://") {
        return Err(UpdateError::InvalidFeed);
    }
    Ok(FeedPackage {
        name,
        publisher,
        version,
        architecture,
    })
}

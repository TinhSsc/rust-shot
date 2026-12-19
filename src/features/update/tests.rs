use super::check::{evaluate_feed, MAX_FEED_BYTES};
use crate::core::update::{ChannelKind, PackageIdentity, UpdateError, Version4};

fn pkg(name: &str, version: &str, arch: &str) -> PackageIdentity {
    PackageIdentity {
        name: name.into(),
        version: Version4::parse(version).unwrap(),
        architecture: arch.into(),
    }
}

fn feed_xml(name: &str, publisher: &str, version: &str, arch: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<AppInstaller xmlns="http://schemas.microsoft.com/appx/appinstaller/2018" Version="{version}" Uri="https://tinhssc.github.io/rust-shot/RustShot.appinstaller">
  <MainPackage Name="{name}" Publisher="{publisher}" Version="{version}" ProcessorArchitecture="{arch}" Uri="https://github.com/TinhSsc/rust-shot/releases/download/beta/rust-shot.msix" />
  <UpdateSettings>
    <OnLaunch HoursBetweenUpdateChecks="8" ShowPrompt="false" UpdateBlocksActivation="false" />
    <AutomaticBackgroundTask />
  </UpdateSettings>
</AppInstaller>"#
    )
}

#[test]
fn same_cargo_version_with_higher_build_is_available() {
    let installed = pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64");
    let xml = feed_xml("TinhSsc.RustShot.Beta", "CN=TinhSsc", "0.3.0.5", "x64");
    assert_eq!(
        evaluate_feed(xml.as_bytes(), &installed, ChannelKind::Beta),
        Ok(crate::core::update::CheckResult::Available(Version4([
            0, 3, 0, 5
        ])))
    );
    let same = feed_xml("TinhSsc.RustShot.Beta", "CN=TinhSsc", "0.3.0.4", "x64");
    assert_eq!(
        evaluate_feed(same.as_bytes(), &installed, ChannelKind::Beta),
        Ok(crate::core::update::CheckResult::UpToDate)
    );
}

#[test]
fn wrong_channel_identity_or_architecture_is_rejected() {
    let installed = pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64");
    let tag_xml = feed_xml("TinhSsc.RustShot", "CN=TinhSsc", "0.4.0.0", "x64");
    assert_eq!(
        evaluate_feed(tag_xml.as_bytes(), &installed, ChannelKind::Beta),
        Err(UpdateError::WrongIdentity)
    );
    let wrong_publisher = feed_xml("TinhSsc.RustShot.Beta", "CN=Other", "0.3.0.5", "x64");
    assert_eq!(
        evaluate_feed(wrong_publisher.as_bytes(), &installed, ChannelKind::Beta),
        Err(UpdateError::WrongIdentity)
    );
    let wrong_arch = feed_xml("TinhSsc.RustShot.Beta", "CN=TinhSsc", "0.3.0.5", "arm64");
    assert_eq!(
        evaluate_feed(wrong_arch.as_bytes(), &installed, ChannelKind::Beta),
        Err(UpdateError::WrongIdentity)
    );
}

#[test]
fn broken_xml_and_external_entities_are_rejected() {
    let installed = pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64");
    assert_eq!(
        evaluate_feed(b"<AppInstaller>", &installed, ChannelKind::Beta),
        Err(UpdateError::InvalidFeed)
    );
    let dtd = br#"<!DOCTYPE foo [<!ENTITY xxe SYSTEM "file:///c:/secret">]>
<AppInstaller Version="1.0.0.0"><MainPackage Name="TinhSsc.RustShot.Beta" Publisher="CN=TinhSsc" Version="9.0.0.0" ProcessorArchitecture="x64" Uri="https://example.com/a.msix" /></AppInstaller>"#;
    assert_eq!(
        evaluate_feed(dtd, &installed, ChannelKind::Beta),
        Err(UpdateError::InvalidFeed)
    );
}

#[test]
fn feed_size_limit_is_enforced() {
    let installed = pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64");
    let huge = vec![b' '; MAX_FEED_BYTES + 1];
    assert_eq!(
        evaluate_feed(&huge, &installed, ChannelKind::Beta),
        Err(UpdateError::TooLarge)
    );
}

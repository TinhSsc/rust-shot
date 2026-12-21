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

use super::identity;
use super::pages;
use super::portable;
use crate::core::update::{Distribution, InstalledUpdate, UpdateUi};
use crate::settings::preferences::LastRunVersion;

fn pages_feed(version: &str, url: &str) -> Vec<u8> {
    format!(
        r#"{{"Assets":[{{"PackageId":"rust-shot","Version":"{version}","Type":"Full","FileName":"rust-shot-{version}-full.nupkg","SHA1":"abc","SHA256":"def","Size":123,"Url":"{url}"}}],"PortableUrl":"https://github.com/TinhSsc/rust-shot/releases/download/beta/rust-shot-win-Portable.zip","ReleaseUrl":"https://github.com/TinhSsc/rust-shot/releases/tag/beta"}}"#
    )
    .into_bytes()
}

#[test]
fn pages_feed_parses_assets_and_download_links() {
    let bytes = pages_feed(
        "0.3.0-beta.42",
        "https://github.com/TinhSsc/rust-shot/releases/download/beta/rust-shot-0.3.0-beta.42-full.nupkg",
    );
    let feed = pages::parse(&bytes).unwrap();
    assert_eq!(feed.assets.len(), 1);
    assert_eq!(
        feed.latest_full().map(|(_, version)| version.to_string()),
        Some("0.3.0-beta.42".to_owned())
    );
    assert!(feed.portable_url.is_some());
    assert!(feed.release_url.is_some());
    let check = portable::evaluate(&feed, "0.3.0-beta.41").unwrap();
    assert_eq!(
        check.available.map(|available| available.label),
        Some("0.3.0-beta.42".to_owned())
    );
    assert!(portable::evaluate(&feed, "0.3.0-beta.42")
        .unwrap()
        .available
        .is_none());
}

#[test]
fn pages_feed_rejects_invalid_payloads_and_foreign_links() {
    assert!(matches!(pages::parse(b"{}"), Err(UpdateError::InvalidFeed)));
    assert!(matches!(
        pages::parse(br#"{"Assets":[]}"#),
        Err(UpdateError::InvalidFeed)
    ));
    let feed = pages::parse(
        br#"{"Assets":[{"PackageId":"rust-shot","Version":"0.3.0-beta.42","Type":"Full","FileName":"a-full.nupkg","Url":"https://example.com/a.nupkg"}],"PortableUrl":"https://example.com/a.zip"}"#,
    )
    .unwrap();
    assert!(feed.assets[0].url.is_none());
    assert!(feed.portable_url.is_none());
}

#[test]
fn setup_download_source_resolves_url_from_another_manager_instance() {
    let url = "https://github.com/TinhSsc/rust-shot/releases/download/beta/rust-shot-0.3.0-beta.45-full.nupkg";
    let bytes = pages_feed("0.3.0-beta.45", url);
    let feed = pages::parse(&bytes).unwrap();
    let _check_source = pages::PagesSource::new("https://example.invalid/beta");
    pages::remember_feed_urls(&feed);
    let _download_source = pages::PagesSource::new("https://example.invalid/beta");
    assert_eq!(
        pages::source_url_for("rust-shot-0.3.0-beta.45-full.nupkg").as_deref(),
        Some(url)
    );
    assert!(pages::source_url_for("missing-full.nupkg").is_none());
}

#[test]
fn build_id_fallback_recognizes_each_beta_and_stable() {
    assert_eq!(
        identity::fallback_version("beta-42-16c0fa5"),
        format!("{}-beta.42", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(identity::fallback_version("tag-v0.3.0-16c0fa5"), "0.3.0");
    assert_eq!(identity::fallback_version("dev"), env!("CARGO_PKG_VERSION"));
    assert_eq!(
        identity::channel_for_version("0.3.0-beta.42", "beta-42-16c0fa5"),
        ChannelKind::Beta
    );
    assert_eq!(
        identity::channel_for_version("0.3.0", "tag-v0.3.0-16c0fa5"),
        ChannelKind::Tag
    );
    assert_eq!(
        identity::version_key("0.3.0-beta.42"),
        Some(Version4([0, 3, 0, 42]))
    );
}

#[test]
fn startup_upgrade_opens_only_once_and_keeps_distribution_marks_separate() {
    let mut last = LastRunVersion::default();
    let mut portable = UpdateUi::from_identity(InstalledUpdate {
        distribution: Distribution::Portable,
        channel: Some(ChannelKind::Beta),
        version_label: "0.3.0-beta.42".into(),
        package: None,
    });
    assert!(!identity::note_startup_version(&mut last, &portable));
    assert_eq!(last.portable.as_deref(), Some("0.3.0-beta.42"));
    assert!(!identity::note_startup_version(&mut last, &portable));

    portable.version_text = Some("0.3.0-beta.43".into());
    assert!(identity::note_startup_version(&mut last, &portable));
    assert_eq!(last.portable.as_deref(), Some("0.3.0-beta.43"));
    assert!(last.msix.is_none());
    assert!(last.setup.is_none());

    let msix = UpdateUi::from_identity(InstalledUpdate {
        distribution: Distribution::Msix,
        channel: Some(ChannelKind::Beta),
        version_label: "0.3.0.32".into(),
        package: None,
    });
    assert!(!identity::note_startup_version(&mut last, &msix));
    assert_eq!(last.portable.as_deref(), Some("0.3.0-beta.43"));
    assert_eq!(last.msix.as_deref(), Some("0.3.0.32"));
}

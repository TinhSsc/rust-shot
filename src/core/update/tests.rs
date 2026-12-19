use super::*;
use std::time::{Duration, Instant};

fn pkg(name: &str, version: &str, arch: &str) -> PackageIdentity {
    PackageIdentity {
        name: name.into(),
        version: Version4::parse(version).unwrap(),
        architecture: arch.into(),
    }
}

#[test]
fn version_compares_four_parts_and_rejects_bad_values() {
    let low = Version4::parse("0.3.0.9").unwrap();
    let high = Version4::parse("0.3.0.10").unwrap();
    assert!(high > low);
    assert_eq!(high.to_string(), "0.3.0.10");
    assert!(Version4::parse("0.3.0").is_none());
    assert!(Version4::parse("0.3.0.70000").is_none());
    assert!(Version4::parse("0.3.0.-1").is_none());
    assert!(Version4::parse("0.3.0.1.2").is_none());
}

#[test]
fn scheduler_runs_one_check_and_repeats_after_eight_hours() {
    let mut ui = UpdateUi::detect(Some(pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64")));
    assert_eq!(ui.channel, Some(ChannelKind::Beta));
    assert_eq!(ui.status, UpdateStatus::Idle);
    let now = Instant::now();
    ui.next_due = Some(now);
    assert!(ui.due(now));
    ui.begin_check();
    assert!(!ui.due(now + Duration::from_secs(10)));
    ui.finish(Ok(CheckResult::UpToDate), now);
    assert_eq!(ui.status, UpdateStatus::UpToDate);
    assert!(!ui.due(now + CHECK_INTERVAL - Duration::from_secs(1)));
    assert!(ui.due(now + CHECK_INTERVAL));
}

#[test]
fn timeout_result_is_reported_as_check_failure() {
    let mut ui = UpdateUi::detect(Some(pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64")));
    let now = Instant::now();
    ui.begin_check();
    ui.finish(Err(UpdateError::Timeout), now);
    assert_eq!(ui.status, UpdateStatus::Failed(UpdateError::Timeout));
    assert_eq!(ui.status.code(), "timeout");
    assert!(!ui.has_update());
    assert!(!ui.due(now + Duration::from_secs(60)));
}

#[test]
fn finish_records_last_checked_after_every_completed_check() {
    let mut ui = UpdateUi::detect(Some(pkg("TinhSsc.RustShot.Beta", "0.3.0.4", "x64")));
    assert!(ui.last_checked.is_none());
    ui.begin_check();
    ui.finish(Ok(CheckResult::UpToDate), Instant::now());
    assert!(ui.last_checked.is_some());
}

#[test]
fn install_is_deferred_while_recording_or_exporting() {
    let mut ui = UpdateUi::default();
    assert!(!ui.queue_install(true));
    assert!(ui.pending_install);
    assert!(!ui.take_pending_install(true));
    assert!(ui.take_pending_install(false));
    assert!(!ui.pending_install);
    assert!(!ui.take_pending_install(false));
    assert!(ui.queue_install(false));
}

#[test]
fn about_version_uses_installed_package_when_present() {
    let portable = UpdateUi::default();
    assert_eq!(portable.version_label(), env!("CARGO_PKG_VERSION"));
    let packaged = UpdateUi::detect(Some(pkg("TinhSsc.RustShot.Beta", "0.3.0.12", "x64")));
    assert_eq!(packaged.version_label(), "0.3.0.12");
    assert_eq!(packaged.feed_url(), ChannelKind::Beta.feed_url());
    let unknown = UpdateUi::detect(Some(pkg("Other.Package", "1.0.0.0", "x64")));
    assert_eq!(unknown.channel, None);
    assert_eq!(unknown.status, UpdateStatus::Unavailable);
}

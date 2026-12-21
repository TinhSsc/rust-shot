use super::*;

#[test]
fn update_panel_shows_new_version_details_and_install_action() {
    use crate::core::update::{ChannelKind, PackageIdentity, UpdateStatus, UpdateUi, Version4};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update = UpdateUi {
        channel: Some(ChannelKind::Beta),
        installed: Some(PackageIdentity {
            name: "TinhSsc.RustShot.Beta".into(),
            version: Version4::parse("0.3.0.4").unwrap(),
            architecture: "x64".into(),
        }),
        status: UpdateStatus::Available(Version4::parse("0.3.0.5").unwrap()),
        ..Default::default()
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    for label in [
        "New version available",
        "A new version is ready. 0.3.0.5",
        "Current version",
        "0.3.0.4",
        "New version",
        "0.3.0.5",
        "Update channel",
        "Beta",
        "What's new?",
        "View release details",
        "Update now",
        "Check again",
    ] {
        assert!(all.iter().any(|t| t == label), "missing {label}: {all:?}");
    }
    let button = text_rect(&out, "Update now").center();
    let cmd = click_at(&ctx, &mut s, button);
    assert!(matches!(cmd, Some(Command::InstallUpdate)));
    let link = text_rect(&out, "View release details").center();
    let cmd = click_at(&ctx, &mut s, link);
    assert!(matches!(cmd, Some(Command::OpenUrl(url)) if url.contains("releases")));
}

#[test]
fn update_panel_offers_native_uninstall_for_installed_builds() {
    use crate::core::update::Distribution;
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update.distribution = Distribution::Setup;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(all.iter().any(|t| t == "Uninstall"), "{all:?}");
    assert!(
        all.iter().any(|t| t == "Open Windows uninstall settings."),
        "{all:?}"
    );
    let cmd = click_at(&ctx, &mut s, text_rect(&out, "Uninstall").center());
    assert!(matches!(cmd, Some(Command::UninstallApp)));
}

#[test]
fn update_panel_explains_portable_has_no_native_uninstall() {
    use crate::core::update::Distribution;
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update.distribution = Distribution::Portable;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(
        all.iter()
            .any(|t| t.contains("Portable builds are not registered for uninstall")),
        "{all:?}"
    );
    assert!(!all.iter().any(|t| t == "Uninstall"), "{all:?}");
}

#[test]
fn update_panel_blocks_install_while_busy_and_shows_reason() {
    use crate::core::update::{UpdateStatus, UpdateUi, Version4};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update = UpdateUi {
        status: UpdateStatus::Available(Version4::parse("0.3.0.5").unwrap()),
        busy: true,
        ..Default::default()
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(
        all.iter()
            .any(|t| t.contains("Cannot update while recording, saving or recovering video.")),
        "{all:?}"
    );
    let button = text_rect(&out, "Update now").center();
    let cmd = click_at(&ctx, &mut s, button);
    assert!(cmd.is_none());
}

#[test]
fn update_panel_shows_failure_reason_and_retry_without_claiming_up_to_date() {
    use crate::core::update::{UpdateError, UpdateStatus, UpdateUi};
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update = UpdateUi {
        channel: Some(crate::core::update::ChannelKind::Beta),
        status: UpdateStatus::Failed(UpdateError::Network),
        last_checked: Some(
            chrono::NaiveDate::from_ymd_opt(2026, 12, 20)
                .unwrap()
                .and_hms_opt(9, 5, 0)
                .unwrap()
                .and_local_timezone(chrono::Local)
                .single()
                .unwrap(),
        ),
        ..Default::default()
    };
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(
        all.iter().any(|t| t == "Could not check for updates"),
        "{all:?}"
    );
    assert!(all.iter().any(|t| t == "No network connection."), "{all:?}");
    assert!(
        all.iter().any(|t| t == "Last attempt: 20/12 09:05"),
        "{all:?}"
    );
    assert!(!all.iter().any(|t| t.contains("up to date")), "{all:?}");
    let button = text_rect(&out, "Try again").center();
    let cmd = click_at(&ctx, &mut s, button);
    assert!(matches!(cmd, Some(Command::CheckUpdate)));
}

#[test]
fn update_panel_check_button_is_disabled_while_checking() {
    use crate::core::update::UpdateStatus;
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update.status = UpdateStatus::Checking;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let all = texts(&out);
    assert!(
        all.iter()
            .any(|t| t.contains("Looking for the latest version")),
        "{all:?}"
    );
    let button = text_rect(&out, "Check").center();
    let cmd = click_at(&ctx, &mut s, button);
    assert!(cmd.is_none());
}

#[test]
fn update_panel_close_returns_to_about_when_opened_from_about() {
    let ctx = Context::default();
    setup(&ctx);
    let mut s = State::default();
    s.prefs.reduce_motion = true;
    s.prefs.lang = Language::En;
    s.panel = Panel::Update;
    s.update_from_about = true;
    let (out, _) = frame(&ctx, &mut s, vec![]);
    let _ = out;
    let close = pos2(s.panel_width() - 14. - 15., 60. + 14. + 15.);
    let cmd = click_at(&ctx, &mut s, close);
    assert!(cmd.is_none());
    assert_eq!(s.panel, Panel::Settings);
    assert!(!s.update_from_about);
}

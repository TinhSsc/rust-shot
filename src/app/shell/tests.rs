use super::*;

#[test]
fn tray_icon_open_keeps_brand_logo_and_adds_green_badge() {
    const PX: usize = 32;
    let logo = logo_rgba(PX as u32);
    let open = icon_rgba_for(IconState::Open);
    assert_eq!(open.len(), logo.len(), "icon size must match logo raster");
    let center = (16 * PX + 16) * 4;
    assert_eq!(&open[center..center + 4], &logo[center..center + 4]);
    let badge = (25 * PX + 25) * 4;
    assert_eq!(&open[badge..badge + 4], &[34, 197, 94, 255]);
}

#[test]
fn tray_icon_logo_fills_the_whole_tile() {
    const PX: usize = 32;
    let logo = logo_rgba(PX as u32);
    let opaque = logo.chunks_exact(4).filter(|pixel| pixel[3] > 200).count();
    assert!(
        opaque > 700,
        "logo raster is cropped to a corner: only {opaque} of {} pixels are opaque",
        PX * PX
    );
    let top = (4 * PX + 16) * 4;
    assert!(logo[top + 3] > 200, "top edge must be filled");
    assert!(
        logo[top] > 230 && logo[top + 1] > 90 && logo[top + 2] < 80,
        "top edge must keep the orange logo gradient"
    );
}

#[test]
fn tray_icon_state_keeps_brand_logo_and_adds_badge() {
    const PX: usize = 32;
    let idle = logo_rgba(PX as u32);
    let recording = icon_rgba_for(IconState::Recording);
    let hidden = icon_rgba_for(IconState::Hidden);
    assert_ne!(recording, idle);
    let center = (16 * PX + 16) * 4;
    assert_eq!(&recording[center..center + 4], &idle[center..center + 4]);
    let badge = (25 * PX + 25) * 4;
    assert_eq!(&recording[badge..badge + 4], &[239, 68, 68, 255]);
    assert_eq!(&hidden[badge..badge + 4], &[156, 163, 175, 255]);
}

#[test]
fn tray_badge_colors_follow_three_icon_states() {
    let badge = |state| {
        let rgba = icon_rgba_for(state);
        let i = (25 * 32 + 25) * 4;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    };
    assert_eq!(badge(IconState::Open), [34, 197, 94, 255]);
    assert_eq!(badge(IconState::Hidden), [156, 163, 175, 255]);
    assert_eq!(badge(IconState::Recording), [239, 68, 68, 255]);
}

#[test]
fn tray_tooltips_use_rust_shot_prefix_in_both_languages() {
    for lang in [crate::i18n::Language::Vi, crate::i18n::Language::En] {
        let t = lang.text();
        for status in [
            TrayStatus::Ready,
            TrayStatus::Hidden,
            TrayStatus::Recording,
            TrayStatus::Paused,
            TrayStatus::Saving,
            TrayStatus::NeedsAttention,
        ] {
            let tip = tooltip_for(t, status);
            assert!(tip.starts_with("Rust Shot — "), "{tip}");
        }
    }
}

#[test]
fn tray_menu_has_fixed_items_and_no_dynamic_hide_show() {
    let t = crate::i18n::Language::Vi.text();
    let (menu, _items) = build_menu(t).unwrap();
    let ids: Vec<String> = menu.items().iter().map(|i| i.id().0.clone()).collect();
    assert!(ids.contains(&"window".to_string()));
    assert!(ids.contains(&"video".to_string()));
    assert!(ids.contains(&"pause".to_string()));
    assert!(!ids.contains(&"hide".to_string()));
    assert!(!ids.contains(&"show".to_string()));
}

#[test]
fn tray_items_update_text_and_enabled_in_place() {
    let t = crate::i18n::Language::Vi.text();
    let (_menu, items) = build_menu(t).unwrap();
    let key = TrayKey {
        status: TrayStatus::Recording,
        icon: IconState::Recording,
        can_hide: true,
        hidden: true,
        recording: true,
        paused: false,
        saving: false,
        lang: crate::i18n::Language::Vi,
    };
    apply_items(&items, t, &key);
    assert_eq!(items.header.text(), t.tray_recording);
    assert_eq!(items.window.text(), t.show_window);
    assert_eq!(items.video.text(), t.stop);
    assert!(items.video.is_enabled());
    assert_eq!(items.pause.text(), t.pause);
    assert!(items.pause.is_enabled());
    let key = TrayKey {
        status: TrayStatus::Saving,
        icon: IconState::Open,
        can_hide: true,
        hidden: false,
        recording: false,
        paused: false,
        saving: true,
        lang: crate::i18n::Language::Vi,
    };
    apply_items(&items, t, &key);
    assert_eq!(items.window.text(), t.hide_window);
    assert_eq!(items.video.text(), t.saving);
    assert!(!items.video.is_enabled());
    assert_eq!(items.pause.text(), t.pause);
    assert!(!items.pause.is_enabled());
}

#[test]
fn focus_raise_only_happens_for_explicit_user_actions() {
    assert!(focuses(&Action::Show));
    assert!(focuses(&Action::Open(crate::Mode::Photo)));
    assert!(focuses(&Action::HotkeyOpen(crate::Mode::Photo)));
    assert!(focuses(&Action::Settings));
    assert!(focuses(&Action::Update));
    assert!(focuses(&Action::Quit));
    assert!(!focuses(&Action::Captured(1, crate::Region::default())));
    assert!(!focuses(&Action::Copied(Ok(()))));
    assert!(!focuses(&Action::StartupData {
        history: vec![],
        sessions: vec![],
        pending: None,
    }));
    assert!(!focuses(&Action::UpdateChecked(Err(
        crate::core::update::UpdateError::Network
    ))));
}

#[test]
fn window_raise_is_skipped_while_nav_is_dragging() {
    assert!(raises_window(&Action::Open(crate::Mode::Photo), false));
    assert!(!raises_window(&Action::Open(crate::Mode::Photo), true));
    assert!(!raises_window(&Action::Show, true));
    assert!(!raises_window(
        &Action::Captured(1, crate::Region::default()),
        false
    ));
}

#[test]
fn drag_signals_only_end_on_move_loop_exit() {
    let s = DragSignals::new();
    assert!(!s.on_message(WM_MOUSEMOVE));
    assert!(!s.take_ended());
    assert!(!s.on_message(WM_MOVE));
    assert!(!s.on_message(WM_WINDOWPOSCHANGED));
    assert!(!s.take_ended());
    assert!(s.on_message(WM_EXITSIZEMOVE));
    assert!(s.take_ended());
    assert!(!s.take_ended());
    s.reset();
    assert!(!s.on_message(WM_MOVE));
    assert!(s.on_message(WM_CANCELMODE));
    assert!(s.take_ended());
    s.reset();
    assert!(!s.take_ended());
}

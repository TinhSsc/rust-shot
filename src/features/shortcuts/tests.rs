use super::*;
use crate::features::shortcuts::conflict::{
    conflict_with, conflicting, validate, warning, Problem, Reserved,
};
use global_hotkey::hotkey::Code;

fn b(text: &str) -> Binding {
    Binding::parse(text).expect("valid test binding")
}

#[test]
fn modifier_order_case_and_aliases_normalize_to_one_value() {
    let wanted = b("Ctrl+Shift+S").canonical();
    for text in [
        "Shift+Ctrl+S",
        "CTRL + SHIFT + s",
        "Control+Shift+S",
        " s+shift+ctrl ",
    ] {
        assert_eq!(
            b(text).canonical(),
            wanted,
            "{text} must normalize like Ctrl+Shift+S"
        );
    }
    assert_eq!(wanted, "ctrl+shift+s");
}

#[test]
fn display_order_is_ctrl_alt_shift_win_then_key() {
    let binding = b("win+shift+alt+ctrl+f8");
    assert_eq!(binding.text(), "Ctrl + Alt + Shift + Win + F8");
    assert_eq!(binding.canonical(), "ctrl+alt+shift+win+f8");
    assert_eq!(binding.chips(), vec!["Ctrl", "Alt", "Shift", "Win", "F8"]);
}

#[test]
fn numpad_enter_is_enter_and_numpad_equal_is_not_supported() {
    assert_eq!(b("ctrl+numpadenter").canonical(), "ctrl+enter");
    assert!(Binding::parse("ctrl+numpadequal").is_none());
    assert_ne!(b("ctrl+1").canonical(), b("ctrl+numpad1").canonical());
}

#[test]
fn conflicts_skip_the_action_itself() {
    let mut s = Shortcuts::default();
    assert_eq!(conflict_with(&s, Id::Shot, b("ctrl+shift+s")), None);
    s.set(Id::Record, Some(b("ctrl+shift+s")), Origin::Custom);
    assert_eq!(
        conflict_with(&s, Id::Shot, b("ctrl+shift+s")),
        Some(Id::Record)
    );
    let mut ids = conflicting(&s);
    ids.sort_by_key(|id| id.index());
    assert_eq!(ids, vec![Id::Shot, Id::Record]);
}

#[test]
fn overwrite_unassigns_the_target_and_releases_the_new_old_key() {
    let before = Shortcuts::default();
    let change = ops::overwrite(&before, Id::Record, Id::Shot, b("ctrl+shift+s"));
    assert_eq!(change.after.get(Id::Shot).key, None);
    assert!(change.after.get(Id::Shot).enabled, "target stays enabled");
    assert_eq!(
        change.after.get(Id::Record).key.as_deref(),
        Some("ctrl+shift+s")
    );
    assert!(
        change
            .after
            .items
            .iter()
            .all(|s| s.key.as_deref() != Some("ctrl+shift+r")),
        "the old combination is free, not transferred"
    );
    assert_eq!(change.before, before, "the snapshot is untouched");
}

#[test]
fn undo_returns_to_the_exact_previous_state() {
    let before = Shortcuts::default();
    let change = ops::overwrite(&before, Id::Record, Id::Shot, b("ctrl+shift+s"));
    let undone = ops::assign(&change.after, Id::Record, b("ctrl+shift+r"));
    let mut restored = change.before.clone();
    restored.normalize();
    assert_eq!(restored, before);
    assert_eq!(
        undone.after.get(Id::Record).key.as_deref(),
        Some("ctrl+shift+r")
    );
}

#[test]
fn cleared_shortcut_survives_a_save_and_load_round_trip() {
    let mut s = Shortcuts::default();
    s.set(Id::Pause, None, Origin::Custom);
    s.normalize();
    let text = serde_json::to_string(&s).unwrap();
    let mut back: Shortcuts = serde_json::from_str(&text).unwrap();
    back.normalize();
    assert_eq!(back.get(Id::Pause).key, None);
    assert_eq!(
        back.get(Id::Pause).origin,
        Origin::Custom,
        "an unassigned key stays custom, never reseeded"
    );
    assert_eq!(back, s);
}

#[test]
fn legacy_config_migrates_and_bad_values_become_unassigned() {
    let keys = [
        "Shift+Ctrl+S".to_owned(),
        "Ctrl+Shift+R".to_owned(),
        String::new(),
        "not a shortcut".to_owned(),
    ];
    let enabled = [true, false, true, true];
    let mut s = from_legacy(&keys, &enabled);
    s.normalize();
    assert_eq!(s.get(Id::Shot).key.as_deref(), Some("ctrl+shift+s"));
    assert_eq!(s.get(Id::Shot).origin, Origin::Default);
    assert_eq!(s.get(Id::Record).key.as_deref(), Some("ctrl+shift+r"));
    assert!(!s.get(Id::Record).enabled);
    assert_eq!(s.get(Id::Pause).key, None);
    assert_eq!(s.get(Id::Pause).origin, Origin::Custom);
    assert_eq!(s.get(Id::Show).key, None);
    assert_eq!(s.get(Id::Stop).key, None);
    let (legacy_keys, legacy_on) = s.legacy();
    assert_eq!(legacy_keys[0], "ctrl+shift+s");
    assert_eq!(legacy_keys[2], "");
    assert!(!legacy_on[1]);
}

#[test]
fn missing_modifier_fixed_keys_and_reserved_keys_are_refused() {
    assert_eq!(validate(b("s")), Err(Problem::MissingModifier));
    assert_eq!(validate(b("1")), Err(Problem::MissingModifier));
    assert_eq!(validate(b("f3")), Err(Problem::Fixed("F3")));
    assert_eq!(validate(b("ctrl+shift+f3")), Err(Problem::Fixed("F3")));
    assert_eq!(validate(b("escape")), Err(Problem::Fixed("Esc")));
    assert_eq!(
        validate(b("ctrl+alt+delete")),
        Err(Problem::Reserved(Reserved::TaskManager))
    );
    assert_eq!(
        validate(b("win+l")),
        Err(Problem::Reserved(Reserved::LockScreen))
    );
    assert_eq!(
        validate(b("win+d")),
        Err(Problem::Reserved(Reserved::System("Win + D")))
    );
    assert_eq!(
        validate(b("ctrl+shift+escape")),
        Err(Problem::Reserved(Reserved::System("Ctrl + Shift + Esc")))
    );
    assert_eq!(
        validate(b("alt+tab")),
        Err(Problem::Reserved(Reserved::System("Alt + Tab")))
    );
    assert_eq!(validate(b("ctrl+shift+f8")), Ok(()));
    assert_eq!(validate(b("f8")), Ok(()));
}

#[test]
fn normalize_drops_reserved_fixed_and_modifierless_persisted_bindings() {
    let mut s = Shortcuts::default();
    s.set(Id::Shot, Some(b("ctrl+alt+delete")), Origin::Custom);
    s.set(Id::Record, Some(b("f3")), Origin::Custom);
    s.set(Id::Pause, Some(b("s")), Origin::Custom);
    s.normalize();
    assert_eq!(s.get(Id::Shot).key, None);
    assert_eq!(s.get(Id::Record).key, None);
    assert_eq!(s.get(Id::Pause).key, None);
    assert_eq!(s.get(Id::Shot).origin, Origin::Custom);
    assert_eq!(
        s.get(Id::Show).key.as_deref(),
        Some("ctrl+shift+space"),
        "valid bindings stay intact"
    );
}

#[test]
fn oem_punctuation_keys_round_trip_and_map_from_vk() {
    assert_eq!(b("ctrl+bracketleft").canonical(), "ctrl+bracketleft");
    assert_eq!(b("ctrl+backquote").text(), "Ctrl + `");
    assert_eq!(from_vk(0xDB), Some(Code::BracketLeft));
    assert_eq!(from_vk(0xDD), Some(Code::BracketRight));
    assert_eq!(from_vk(0xBA), Some(Code::Semicolon));
    assert_eq!(from_vk(0xDE), Some(Code::Quote));
    assert_eq!(from_vk(0xC0), Some(Code::Backquote));
    assert_eq!(from_vk(0xBD), Some(Code::Minus));
    assert_eq!(from_vk(0xBB), Some(Code::Equal));
    assert_eq!(key_label(Code::BracketLeft), "[");
}

#[test]
fn altgr_is_a_warning_not_a_refusal() {
    let binding = b("ctrl+alt+k");
    assert_eq!(validate(binding), Ok(()));
    assert_eq!(warning(binding), Some(Problem::AltGr));
    assert_eq!(
        Problem::AltGr.text(true),
        "Tổ hợp Ctrl + Alt có thể do phím AltGr tạo ra trên bàn phím của bạn."
    );
}

#[test]
fn unsupported_keys_are_refused() {
    let binding = Binding::new(Mods::default(), Code::NumpadEqual);
    assert_eq!(validate(binding), Err(Problem::Unsupported));
    assert_eq!(from_vk(0x92), Some(Code::NumpadEqual));
    assert_eq!(Scope::default(), Scope::Global);
}

#[test]
fn disabled_rows_do_not_count_as_active_conflicts() {
    let mut s = Shortcuts::default();
    s.set(Id::Record, Some(b("ctrl+shift+s")), Origin::Custom);
    assert_eq!(conflicting(&s).len(), 2);
    s.get_mut(Id::Record).enabled = false;
    assert!(conflicting(&s).is_empty(), "a disabled row cannot clash");
    assert_eq!(
        conflict_with(&s, Id::Shot, b("ctrl+shift+s")),
        Some(Id::Record),
        "assigning the same key still has to ask"
    );
}

#[test]
fn common_shortcuts_only_warn() {
    assert_eq!(validate(b("ctrl+c")), Ok(()));
    assert_eq!(warning(b("ctrl+c")), Some(Problem::Interference));
    assert_eq!(warning(b("ctrl+shift+s")), None);
    assert_eq!(warning(b("f8")), Some(Problem::Interference));
}

#[test]
fn restore_produces_the_default_even_when_it_is_taken() {
    let mut s = Shortcuts::default();
    s.set(Id::Shot, None, Origin::Custom);
    s.set(Id::Record, Some(b("ctrl+shift+s")), Origin::Custom);
    let change = ops::restore(&s, Id::Shot);
    assert_eq!(
        change.after.get(Id::Shot).key.as_deref(),
        Some("ctrl+shift+s")
    );
    assert_eq!(
        conflict_with(&change.after, Id::Shot, b("ctrl+shift+s")),
        Some(Id::Record),
        "the UI must ask before writing a conflicting default"
    );
}

#[test]
fn restore_all_only_rewrites_shortcuts() {
    let mut s = Shortcuts::default();
    s.set(Id::Shot, None, Origin::Custom);
    s.set(Id::Record, Some(b("ctrl+shift+s")), Origin::Custom);
    s.get_mut(Id::Pause).enabled = false;
    let change = ops::restore_all(&s);
    assert_eq!(
        change.after.get(Id::Shot).key.as_deref(),
        Some("ctrl+shift+s")
    );
    assert_eq!(
        change.after.get(Id::Record).key.as_deref(),
        Some("ctrl+shift+r")
    );
    assert_eq!(change.after.get(Id::Stop).key, None);
    assert!(
        !change.after.get(Id::Pause).enabled,
        "the enabled switch belongs to the same group but is not a key"
    );
    assert_eq!(change.after.get(Id::Show).scope, Scope::Global);
}

#[test]
fn every_action_has_one_entry_and_unique_global_keys() {
    let mut s = Shortcuts::default();
    s.items.push(Shortcut {
        id: Id::Record,
        key: Some("ctrl+shift+s".into()),
        enabled: true,
        scope: Scope::Global,
        origin: Origin::Custom,
        override_windows: false,
    });
    s.items.push(Shortcut {
        id: Id::Shot,
        key: Some("".into()),
        enabled: true,
        scope: Scope::Global,
        origin: Origin::Custom,
        override_windows: false,
    });
    s.normalize();
    assert_eq!(s.items.len(), Id::ALL.len());
    assert_eq!(s.get(Id::Shot).key, None);
    let mut keys: Vec<_> = s.items.iter().filter_map(|i| i.key.clone()).collect();
    let total = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), total, "one owner per global combination");
}

#[test]
fn default_table_matches_the_shipped_shortcuts() {
    assert_eq!(Id::ALL.len(), crate::core::shortcuts::COUNT);
    let defaults = Shortcuts::default();
    for id in [Id::AddSession, Id::ToggleShow, Id::Collapse, Id::Expand] {
        assert_eq!(default_text(id), None);
        assert_eq!(defaults.get(id).key, None);
    }
    assert_eq!(default_text(Id::Shot), Some("ctrl+shift+s"));
    assert_eq!(default_text(Id::Record), Some("ctrl+shift+r"));
    assert_eq!(default_text(Id::Pause), Some("ctrl+shift+p"));
    assert_eq!(default_text(Id::Show), Some("ctrl+shift+space"));
    assert_eq!(default_text(Id::Stop), None);
    let s = Shortcuts::default();
    assert_eq!(
        s.legacy().0,
        [
            "ctrl+shift+s",
            "ctrl+shift+r",
            "ctrl+shift+p",
            "ctrl+shift+space"
        ]
    );
}

#[test]
fn prioritized_regular_shortcut_survives_normalize_but_locked_windows_key_does_not() {
    let mut s = Shortcuts::default();
    let taken = b("ctrl+shift+d");
    s.set_override(Id::Shot, taken, Origin::Custom);
    s.normalize();
    assert_eq!(s.binding(Id::Shot), Some(taken));
    assert!(s.get(Id::Shot).override_windows);
    assert_eq!(s.overrides(), vec![(Id::Shot, taken)]);
    s.set_override(Id::Shot, b("win+l"), Origin::Custom);
    s.normalize();
    assert_eq!(s.binding(Id::Shot), None);
    assert!(!s.get(Id::Shot).override_windows);
}

#[test]
fn virtual_keys_cover_numpad_and_print_screen() {
    assert_eq!(from_vk(0x2C), Some(Code::PrintScreen));
    assert_eq!(from_vk(0x61), Some(Code::Numpad1));
    assert_eq!(from_vk(0x31), Some(Code::Digit1));
    assert_eq!(from_vk(0x70), Some(Code::F1));
    assert_eq!(from_vk(0x87), Some(Code::F24));
    assert!(is_modifier_vk(0x11));
    assert!(!is_modifier_vk(0x41));
}

#[test]
fn overridden_windows_shortcut_survives_normalize_and_lists_override() {
    let mut s = Shortcuts::default();
    let win_shift_s = b("win+shift+s");
    s.set_override(Id::Shot, win_shift_s, Origin::Custom);
    assert_eq!(s.binding(Id::Shot), Some(win_shift_s));
    assert!(s.get(Id::Shot).override_windows);
    assert_eq!(s.overrides(), vec![(Id::Shot, win_shift_s)]);
    s.normalize();
    assert_eq!(s.binding(Id::Shot), Some(win_shift_s));
    assert!(s.get(Id::Shot).override_windows);
    s.get_mut(Id::Shot).enabled = false;
    assert!(s.overrides().is_empty());
    s.get_mut(Id::Shot).enabled = true;
    s.set(Id::Shot, Some(b("ctrl+alt+k")), Origin::Custom);
    assert!(!s.get(Id::Shot).override_windows);
    assert!(s.overrides().is_empty());
}

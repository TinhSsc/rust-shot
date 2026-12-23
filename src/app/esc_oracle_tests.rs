use super::input::{esc_decide, EscDecision, EscSnapshot};
use crate::core::oracle::{shrink_sequence, Rng};
use crate::ui::toolbar::{ExportView, Panel};

fn esc_layer(d: EscDecision) -> u8 {
    match d {
        EscDecision::None => 0,
        EscDecision::CaptureEscape | EscDecision::ClearConfirmAll => 1,
        EscDecision::ClosePopover | EscDecision::CloseScopeSub => 2,
        EscDecision::CancelPending => 3,
        EscDecision::CloseExportLarge
        | EscDecision::CloseExportEditor
        | EscDecision::CloseExportView
        | EscDecision::CloseExportPanel
        | EscDecision::ClearSection
        | EscDecision::ClosePanel => 4,
        EscDecision::RestoreAnchor => 5,
        EscDecision::ClearKeyboardAnchor | EscDecision::CancelSelecting => 6,
    }
}

#[derive(Clone, Copy, Debug)]
struct EscModel {
    snap: EscSnapshot,
}

impl EscModel {
    /// Mirrors the flag transitions of `App::escape_key` on pure state so the
    /// test can assert one-layer progress and termination without a native App.
    fn apply(&mut self, d: EscDecision) -> EscSnapshot {
        let before = self.snap;
        let s = &mut self.snap;
        match d {
            EscDecision::None => {}
            // App::escape_key returns for capture so the capture UI consumes Esc
            // and cancels capture in the same pass (features/shortcuts/ui/capture.rs).
            EscDecision::CaptureEscape => s.capture_active = false,
            EscDecision::ClearConfirmAll => s.confirm_all = false,
            EscDecision::ClosePopover => s.has_popover = false,
            EscDecision::CloseScopeSub => s.has_scope_sub = false,
            EscDecision::CancelPending => {
                s.has_pending = false;
                s.selecting = true;
            }
            EscDecision::CloseExportLarge => s.export_large = false,
            EscDecision::CloseExportEditor => s.export_view = ExportView::Advanced,
            EscDecision::CloseExportView => s.export_view = ExportView::Basic,
            EscDecision::CloseExportPanel => {
                s.panel = Panel::None;
                s.export_group = false;
            }
            EscDecision::ClosePanel => {
                s.panel = Panel::None;
                s.section = false;
            }
            EscDecision::ClearSection => s.section = false,
            EscDecision::RestoreAnchor => s.has_anchor = false,
            EscDecision::ClearKeyboardAnchor => s.has_keyboard_anchor = false,
            EscDecision::CancelSelecting => {
                s.selecting = false;
                s.has_keyboard_anchor = false;
            }
        }
        before
    }

    fn check_step(&mut self) -> Option<u8> {
        let d = esc_decide(&self.snap);
        if d == EscDecision::None {
            let before = self.apply(d);
            assert_eq!(self.snap, before, "bottom Esc khong duoc thay doi state");
            return None;
        }
        let before = self.apply(d);
        assert_ne!(
            self.snap, before,
            "non-None decision phai tien mot lop: {d:?}"
        );
        Some(esc_layer(d))
    }
}

fn base_snap() -> EscSnapshot {
    EscSnapshot {
        shortcuts_page: false,
        capture_active: false,
        confirm_all: false,
        has_popover: false,
        has_scope_sub: false,
        has_pending: false,
        panel: Panel::None,
        export_group: false,
        export_view: ExportView::Basic,
        export_large: false,
        section: false,
        has_anchor: false,
        selecting: false,
        has_keyboard_anchor: false,
    }
}

#[test]
fn esc_spec_chain_clears_exactly_one_layer_in_priority_order() {
    let mut m = EscModel {
        snap: EscSnapshot {
            shortcuts_page: true,
            capture_active: true,
            confirm_all: true,
            has_popover: true,
            panel: Panel::Settings,
            export_group: true,
            export_view: ExportView::Editor,
            export_large: true,
            section: true,
            has_pending: true,
            has_anchor: true,
            selecting: true,
            has_keyboard_anchor: true,
            ..base_snap()
        },
    };
    let mut layers = Vec::new();
    let mut decisions = Vec::new();
    for _ in 0..20 {
        let d = esc_decide(&m.snap);
        decisions.push(d);
        match m.check_step() {
            Some(layer) => layers.push(layer),
            None => break,
        }
    }
    // Pending countdown must be cancelled (layer 3) BEFORE closing child panel (layer 4).
    let pending_pos = decisions
        .iter()
        .position(|d| *d == EscDecision::CancelPending)
        .expect("pending cancelled");
    let panel_pos = decisions
        .iter()
        .position(|d| esc_layer(*d) == 4)
        .expect("panel layer present");
    assert!(
        pending_pos < panel_pos,
        "Esc phai huy hen gio truoc dong panel con: {decisions:?}"
    );
    assert!(
        layers.windows(2).all(|w| w[0] <= w[1]),
        "priority chi di xuong, khong quay nguoc len lop cao hon: {layers:?}"
    );
    assert_eq!(esc_decide(&m.snap), EscDecision::None);
}

#[test]
fn esc_exhaustive_combinations_terminate_and_respect_single_layer_rule() {
    for bits in 0u32..(1 << 11) {
        for panel in [Panel::None, Panel::Scope, Panel::Settings, Panel::Quit] {
            let bit = |i: u32| bits & (1 << i) != 0;
            let export_group = panel == Panel::Settings && bit(8);
            let snap = EscSnapshot {
                shortcuts_page: bit(0),
                capture_active: bit(1),
                confirm_all: bit(2),
                has_popover: bit(3),
                has_scope_sub: bit(4),
                has_pending: bit(5),
                panel,
                export_group,
                export_view: if bit(9) {
                    ExportView::Editor
                } else {
                    ExportView::Basic
                },
                export_large: bit(10),
                section: bit(6),
                has_anchor: bit(7),
                selecting: bit(6) || bit(7),
                has_keyboard_anchor: bit(7),
            };
            assert_eq!(
                esc_decide(&snap),
                esc_decide(&snap),
                "esc_decide la pure deterministic"
            );
            let mut m = EscModel { snap };
            let mut prev_layer = 0u8;
            let mut ended = false;
            for _ in 0..16 {
                match m.check_step() {
                    Some(layer) => {
                        assert!(
                            layer >= prev_layer,
                            "Esc khong duoc nhay len lop cao hon: {prev_layer} -> {layer}"
                        );
                        prev_layer = layer;
                    }
                    None => {
                        ended = true;
                        break;
                    }
                }
            }
            assert!(ended, "chuoi Esc phai hoi tu ve bottom no-op: {snap:?}");
        }
    }
}

#[test]
fn esc_bottom_layer_is_noop_and_never_hides_or_quits() {
    let s = base_snap();
    assert_eq!(esc_decide(&s), EscDecision::None);
    assert_eq!(esc_layer(EscDecision::None), 0);
    // Exhaustively verify the bottom-most reachable decision is always None.
    let mut m = EscModel { snap: s };
    assert_eq!(m.check_step(), None);
    assert_eq!(m.check_step(), None);
}

#[test]
fn esc_seeded_random_sequences_preserve_priority_invariants() {
    for seed in 1..=24u64 {
        let mut rng = Rng::new(seed);
        for _ in 0..40 {
            let panel = [
                Panel::None,
                Panel::Scope,
                Panel::Settings,
                Panel::Quit,
                Panel::More,
            ][rng.below(5)];
            let snap = EscSnapshot {
                shortcuts_page: rng.chance(40),
                capture_active: rng.chance(25),
                confirm_all: rng.chance(25),
                has_popover: rng.chance(25),
                has_scope_sub: rng.chance(40),
                has_pending: rng.chance(30),
                panel,
                export_group: panel == Panel::Settings && rng.chance(50),
                export_view: [ExportView::Basic, ExportView::Advanced, ExportView::Editor]
                    [rng.below(3)],
                export_large: rng.chance(40),
                section: rng.chance(40),
                has_anchor: rng.chance(25),
                selecting: rng.chance(40),
                has_keyboard_anchor: rng.chance(30),
            };
            let mut m = EscModel { snap };
            let mut prev = 0u8;
            for step in 0..16 {
                let before = m.snap;
                match m.check_step() {
                    Some(layer) => {
                        assert!(
                            layer >= prev,
                            "seed={seed} step={step} state={before:?} dao lop {prev}->{layer}"
                        );
                        prev = layer;
                    }
                    None => break,
                }
            }
        }
    }
}

#[test]
fn shrink_sequence_minimizes_failing_input_and_is_deterministic() {
    let original: Vec<u32> = (0..64).collect();
    let predicate = |seq: &[u32]| seq.contains(&17) && seq.contains(&41);
    assert!(predicate(&original));
    let minimal = shrink_sequence(&original, 400, &mut |s| predicate(s));
    assert!(predicate(&minimal), "rut gon van phai gay loi");
    assert!(
        minimal.len() <= 4,
        "shrinker loai bo phan khong can: {minimal:?}"
    );
    let minimal2 = shrink_sequence(&original, 400, &mut |s| predicate(s));
    assert_eq!(minimal, minimal2, "shrinker deterministic cho CI repro");
}

use super::*;
use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::GetWindowRect};
impl App {
    fn hidden_panel_layout(
        &mut self,
        b: Region,
        panel: Option<Region>,
        s: f32,
    ) -> Option<(egui::Rect, Option<egui::Rect>)> {
        let px = |v: f32| (v * s).round() as i32;
        let mut r = panel?;
        r.x = b.x + b.w - r.w - px(12.).min(b.w - r.w);
        r.y = (b.y + b.h - r.h - px(62.)).max(b.y);
        self.overlay.layout(
            Region {
                x: r.x,
                y: r.y,
                w: 0,
                h: 0,
            },
            Some(r),
            false,
            s,
            false,
        );
        self.previous = None;
        Some((
            egui::Rect::NOTHING,
            Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(r.w as f32 / s, r.h as f32 / s),
            )),
        ))
    }
}

/// Decides once whether a panel sits below or above the NAV, then keeps that
/// side for the whole panel lifecycle. A sticky side keeps the container's top
/// edge (and therefore the NAV's local position) stable while the cached panel
/// height changes during fade-in/out, preventing the NAV from jumping.
/// Taskbar mode keeps the NAV on the top edge of its monitor; Dock mode keeps
/// the free-floating position.
pub(super) fn dock_position(
    x: i32,
    y: i32,
    monitor: Region,
    dock: crate::settings::preferences::NavDock,
) -> (i32, i32) {
    match dock {
        crate::settings::preferences::NavDock::Taskbar => (x, monitor.y),
        crate::settings::preferences::NavDock::Dock => (x, y),
    }
}

fn panel_side(below: i32, h: i32, sticky: Option<bool>) -> bool {
    sticky.unwrap_or(below >= h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_side_stays_fixed_through_panel_height_changes() {
        let below = 300;
        let first = panel_side(below, 420, None);
        assert!(!first, "large panel should open above the NAV");
        assert_eq!(
            panel_side(below, 120, Some(first)),
            first,
            "shrinking cached height must not flip the panel across the NAV"
        );
        assert_eq!(panel_side(below, 1, Some(first)), first);
    }

    #[test]
    fn panel_side_prefers_below_when_space_allows() {
        assert!(panel_side(800, 420, None));
    }

    #[test]
    fn dock_position_snaps_taskbar_to_monitor_top_and_keeps_dock() {
        use crate::settings::preferences::NavDock;
        let monitor = Region {
            x: -1920,
            y: -200,
            w: 1920,
            h: 1080,
        };
        assert_eq!(
            dock_position(100, 55, monitor, NavDock::Taskbar),
            (100, -200)
        );
        assert_eq!(dock_position(100, 55, monitor, NavDock::Dock), (100, 55));
    }
}

include!("layout_layout_1.rsinc");

use super::*;
use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::GetWindowRect};
impl App {
    pub(super) fn layout(
        &mut self,
        ctx: &egui::Context,
        s: f32,
        drag_ended: bool,
    ) -> (egui::Rect, Option<egui::Rect>) {
        let mut current = unsafe { std::mem::zeroed::<RECT>() };
        unsafe {
            GetWindowRect(self.shell.bus.hwnd as _, &mut current);
        }
        let moving = self.bar.moving_nav;
        let origin_moved = !moving
            && self
                .previous
                .is_some_and(|p| p != (current.left, current.top));
        if !moving && (origin_moved || drag_ended) {
            let ox = (self.offset.0 * s).round() as i32;
            let oy = (self.offset.1 * s).round() as i32;
            self.pos = Some((current.left + ox, current.top + oy));
        }
        let (x, y) = self.pos.unwrap_or_default();
        let b = crate::platform::overlay::monitor_at_or_first(x, y).unwrap_or(self.overlay.screen);
        self.bar.narrow = b.w as f32 / s < toolbar::MAX_WIDTH;
        let (width, h) = self.bar.dimensions(ctx, b.w as f32 / s);
        let px = |v: f32| (v * s).round() as i32;
        let w = px(width).min(b.w);
        let height = px(toolbar::HEIGHT);
        let (x, y) = *self.pos.get_or_insert((b.x + (b.w - w) / 2, b.y + px(24.)));
        let nav = Region {
            x: x.clamp(b.x, b.x + b.w - w),
            y: y.clamp(b.y, (b.y + b.h - height).max(b.y)),
            w,
            h: height,
        };
        if !moving {
            let final_pos = (nav.x, nav.y);
            let changed = self.pos != Some(final_pos);
            self.pos = Some(final_pos);
            if changed || origin_moved || drag_ended {
                self.bar.prefs.position = self.bar.prefs.remember_position.then_some(final_pos);
            }
        }
        let (pw, offset) = self.bar.panel_geometry(ctx, width);
        let anchor = nav.x + px(offset);
        let panel = (h > 0.).then(|| {
            let w = px(pw).min(b.w);
            let below = b.y + b.h - nav.y - height - px(6.);
            let above = nav.y - b.y - px(6.);
            let h = px(h).min(above.max(below)).max(1);
            // Choose the side once per panel lifecycle. Re-evaluating `below >= h`
            // on every frame flips the panel across the NAV when its cached height
            // changes during fade-out, which makes the whole NAV jump.
            let side = panel_side(below, h, self.panel_side);
            self.panel_side = Some(side);
            Region {
                x: (anchor - w / 2).clamp(b.x, b.x + b.w - w),
                y: if side {
                    nav.y + height + px(6.)
                } else {
                    nav.y - h - px(6.)
                },
                w,
                h,
            }
        });
        if panel.is_none() {
            self.panel_side = None;
        }
        if self.hidden {
            if let Some(out) = self.hidden_panel_layout(b, panel, s) {
                return out;
            }
        }
        let left = panel.map_or(nav.x, |r| nav.x.min(r.x));
        let top = panel.map_or(nav.y, |r| nav.y.min(r.y));
        let select = !self.bar.moving_nav
            && !self.hidden
            && !self.bar.folded
            && self.bar.selecting
            && self.bar.panel == Panel::None
            && self.jobs.pending.is_none()
            && (self.jobs.video.is_none() || self.bar.mode == Mode::Photo);
        self.overlay.layout(nav, panel, select, s, moving);
        self.previous = Some((left, top));
        self.offset = ((nav.x - left) as f32 / s, (nav.y - top) as f32 / s);
        let (origin_x, origin_y) = if moving {
            (left, top)
        } else {
            (current.left, current.top)
        };
        self.feedback
            .tick_snap(select && self.bar.prefs.effects.snap);
        self.paint_effects(ctx, select);
        if select {
            let others: Vec<Region> =
                if self.bar.mode == Mode::Video && self.bar.prefs.video.multi_source {
                    self.bar
                        .sources
                        .sources
                        .iter()
                        .filter(|s| Some(s.id) != self.bar.sources.selected)
                        .map(|s| s.area)
                        .collect()
                } else {
                    Vec::new()
                };
            self.overlay.selections(self.bar.selection, &others);
        }
        self.overlay.hint(
            select && self.bar.mode == Mode::Photo && self.anchor.is_some(),
            self.bar.prefs.lang.text().release_to_capture,
        );
        self.overlay.commit();
        #[cfg(debug_assertions)]
        crate::ui::toolbar::trace::overlay(select, self.overlay.published_selection());
        let local = |r: Region| {
            egui::Rect::from_min_size(
                egui::pos2((r.x - origin_x) as f32 / s, (r.y - origin_y) as f32 / s),
                egui::vec2(r.w as f32 / s, r.h as f32 / s),
            )
        };
        (local(nav), panel.map(local))
    }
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
}

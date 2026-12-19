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
            Region {
                x: (anchor - w / 2).clamp(b.x, b.x + b.w - w),
                y: if below >= h {
                    nav.y + height + px(6.)
                } else {
                    nav.y - h - px(6.)
                },
                w,
                h,
            }
        });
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
            let mut actual = unsafe { std::mem::zeroed::<RECT>() };
            unsafe {
                GetWindowRect(self.shell.bus.hwnd as _, &mut actual);
            }
            (actual.left, actual.top)
        };
        self.feedback
            .tick_snap(select && self.bar.prefs.effects.snap);
        self.paint_effects(ctx, select);
        if select {
            self.overlay.selection(self.bar.selection);
        }
        self.overlay.hint(
            select && self.bar.mode == Mode::Photo && self.anchor.is_some(),
            self.bar.prefs.tr("Thả chuột để chụp", "Release to capture"),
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

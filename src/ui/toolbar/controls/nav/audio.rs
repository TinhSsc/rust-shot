use super::super::super::*;
use super::base::ButtonSpec;
use super::model::{mic_icon, system_icon, NavTone};
use super::Nav;

pub(super) struct AudioSpec<'a> {
    pub(super) key: &'a str,
    pub(super) x: f32,
    pub(super) width: f32,
    pub(super) on: bool,
    pub(super) available: bool,
    pub(super) error: bool,
    pub(super) mic: bool,
    pub(super) tip: &'a str,
    pub(super) alpha: f32,
    pub(super) level: f32,
}

impl Nav<'_> {
    pub(super) fn audio_toggle(&mut self, a: &mut State, spec: AudioSpec) -> bool {
        let icon = if spec.mic {
            mic_icon(spec.on, spec.available, spec.error)
        } else {
            system_icon(spec.on, spec.available, spec.error)
        };
        let r = self.slot(spec.x, spec.width);
        // An error stays clickable: the click opens the audio panel with the
        // reason and quick toggles instead of doing nothing.
        let enabled = spec.available;
        let hit = self.button(ButtonSpec {
            key: spec.key,
            rect: r,
            bg_rect: r,
            tip: spec.tip,
            enabled,
            selected: spec.on && !spec.error,
            loading: false,
            error: spec.error,
            tone: NavTone::Neutral,
            radius: 14,
            alpha: spec.alpha,
        });
        let instant = self.static_icons || self.moving || self.reduce;
        icon.paint_motion(
            self.ui,
            Id::new(("tool.icon", self.row, spec.key)),
            r.center(),
            hit.icon,
            20.,
            hit.hovered,
            hit.clicked,
            0.,
            instant,
        );
        if spec.mic && spec.on && !spec.error && spec.level > 0.01 {
            self.level_bars(spec.x, spec.level, spec.alpha);
        }
        if hit.clicked && !spec.error {
            let now = self.ui.input(|i| i.time);
            a.audio_flash = Some((!spec.on, now));
        }
        self.audio_flash(a, &r, spec.alpha);
        hit.clicked
    }

    fn audio_flash(&self, a: &State, r: &Rect, alpha: f32) {
        let Some((_, at)) = a.audio_flash else {
            return;
        };
        let now = self.ui.input(|i| i.time);
        let elapsed = (now - at).max(0.);
        if elapsed >= 0.35 || self.motion_reduced {
            return;
        }
        let fade = 1. - (elapsed as f32 / 0.35);
        self.ui.painter().rect_stroke(
            r.expand(1.5),
            15,
            Stroke::new(1.5_f32, self.p.focus.gamma_multiply(alpha * fade)),
            StrokeKind::Outside,
        );
        crate::ui::repaint::after(self.ui.ctx(), std::time::Duration::from_millis(16));
    }

    fn level_bars(&self, x: f32, level: f32, alpha: f32) {
        let c = self.at(x);
        let level = level.clamp(0., 1.);
        for i in 0..4 {
            let h = (2. + level * (4. + i as f32 * 1.5)).min(9.);
            let bx = c.x - 9. + i as f32 * 5.;
            let bar = Rect::from_min_size(pos2(bx, c.y + 13. - h), vec2(2.5, h));
            self.ui.painter().rect_filled(
                bar,
                1,
                self.p.blue.gamma_multiply(alpha * (0.5 + 0.5 * level)),
            );
        }
    }
}

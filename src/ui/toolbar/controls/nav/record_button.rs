use super::super::super::*;
use super::base::ButtonSpec;
use super::idle::ActionFlags;
use super::model::NavTone;
use super::{record_tip, Nav};

impl Nav<'_> {
    pub(super) fn idle_record_button(
        &mut self,
        a: &mut State,
        x: f32,
        flags: ActionFlags,
        extra: f32,
    ) -> Option<Command> {
        let t = a.prefs.lang.text();
        let ActionFlags {
            ready,
            photo_busy,
            photo_loading,
            video,
        } = flags;
        let rect = if video {
            self.record_rect(x, extra)
        } else if photo_busy {
            self.slot(x + 49., 86.).expand2(vec2(0., 2.))
        } else {
            return None;
        };
        if video && rect.width() < 2. {
            return None;
        }
        let layout_alpha = (self.layout.alpha(rect.right())
            * ((rect.width() - 2.) / 12.).clamp(0., 1.))
        .clamp(0., 1.);
        if layout_alpha <= 0.001 {
            return None;
        }
        let countdown = a.countdown.is_some();
        let starting = a.starting();
        let loading = starting || photo_loading;
        let settling = photo_busy && !photo_loading && !countdown && !starting;
        let ready_action = ready && !loading && !settling && !countdown;
        let action = if countdown {
            Some(Command::Cancel)
        } else if ready_action {
            Some(Command::Start)
        } else {
            None
        };
        let (tone, selected) = if countdown || settling {
            (NavTone::Neutral, true)
        } else if ready_action {
            (NavTone::Primary, true)
        } else {
            (NavTone::Primary, false)
        };
        let tip = if countdown {
            t.cancel.to_owned()
        } else if loading {
            t.record_starting.to_owned()
        } else if settling {
            t.record_busy.to_owned()
        } else if ready_action {
            record_tip(a, t)
        } else if a.selection.is_none() {
            t.record_needs_region.to_owned()
        } else {
            t.record_busy.to_owned()
        };
        let hit = self.button(ButtonSpec {
            key: "nav_record",
            rect,
            bg_rect: rect,
            tip: &tip,
            enabled: action.is_some() || settling,
            selected,
            loading: loading && !countdown,
            error: false,
            tone,
            radius: theme::ACTION_RADIUS,
            alpha: layout_alpha,
        });
        let cmd = if hit.clicked { action } else { None };
        self.record_content(a, rect, ready_action, loading || countdown, settling);
        cmd
    }

    fn record_content(&mut self, a: &State, rect: Rect, ready: bool, busy: bool, settling: bool) {
        let t = a.prefs.lang.text();
        let state_code = if a.countdown.is_some() {
            1
        } else if busy {
            2
        } else if settling {
            3
        } else {
            0
        };
        let key = (if a.mode == Mode::Video { 1u64 } else { 0 }) << 8 | state_code;
        let content_alpha = motion::enter(
            self.ui.ctx(),
            Id::new("nav.record.content"),
            key,
            self.reduce || self.moving,
        );
        let r = self.r;
        let p = self.p;
        let reduce = self.reduce;
        let motion_reduced = self.motion_reduced;
        let static_buttons = self.static_buttons;
        let static_icons = self.static_icons;
        let moving = self.moving;
        let row = self.row;
        let layout = self.layout;
        let mut child = self.ui.new_child(UiBuilder::new().max_rect(r));
        child.set_clip_rect(rect);
        child.set_opacity(content_alpha.max(0.001));
        let nav = Nav {
            ui: &mut child,
            r,
            p,
            reduce,
            motion_reduced,
            static_buttons,
            static_icons,
            moving,
            row,
            layout,
        };
        let cx = rect.center().x - r.left();
        if let Some(n) = a.countdown {
            let label = format!("{:02}:{:02}", n / 60, n % 60);
            if rect.width() >= 64. {
                nav.text(cx - 10., &label, 14., p.blue);
                let close_rect = Rect::from_center_size(nav.at(cx + 26.), vec2(20., 24.));
                let hovered = nav
                    .ui
                    .input(|i| i.pointer.hover_pos())
                    .is_some_and(|pt| close_rect.contains(pt));
                Icon::Close.paint_motion(
                    nav.ui,
                    Id::new("nav.countdown.close"),
                    nav.at(cx + 26.),
                    p.blue,
                    16.,
                    hovered,
                    false,
                    0.,
                    nav.static_icons || nav.moving || nav.reduce,
                );
            } else {
                nav.text(cx, &label, 14., p.blue);
            }
        } else if busy {
            nav.spinner(cx, 1.);
        } else {
            let width = rect.width();
            let label_t = ((width - 50.) / 14.).clamp(0., 1.);
            let compact_x = rect.left() + (width * 0.5).min(20.);
            let full_x = rect.center().x - 23.;
            let circle_x = compact_x + (full_x - compact_x) * label_t - r.left();
            let color = if !ready || settling {
                p.muted
            } else {
                p.on_danger
            };
            nav.ui.painter().circle_filled(nav.at(circle_x), 6., color);
            if label_t > 0.01 {
                nav.text_a(cx + 11., t.start, 14., color, label_t);
            }
        }
    }
}

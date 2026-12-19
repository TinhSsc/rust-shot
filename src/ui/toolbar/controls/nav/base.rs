use super::super::super::*;
use super::Nav;

impl Nav<'_> {
    pub(crate) fn reveal(&mut self, right: f32) -> bool {
        let alpha = ((self.r.width() - 39. - right) / 16.).clamp(0., 1.);
        self.ui.set_opacity(self.opacity * alpha);
        alpha > 0.
    }
    pub(crate) fn at(&self, x: f32) -> Pos2 {
        pos2(self.r.left() + x, self.r.center().y)
    }
    pub(crate) fn slot(&self, x: f32, w: f32) -> Rect {
        Rect::from_center_size(self.at(x), vec2(w, 32.))
    }
    pub(crate) fn red(&self) -> Color32 {
        self.p.danger
    }
    pub(crate) fn text(&self, x: f32, s: &str, size: f32, c: Color32) {
        self.ui
            .painter()
            .text(self.at(x), Align2::CENTER_CENTER, s, theme::strong(size), c);
    }
    pub(crate) fn line(&self, x: f32) {
        let c = self.at(x);
        self.ui.painter().vline(
            c.x,
            c.y - 11. ..=c.y + 11.,
            Stroke::new(1_f32, self.p.divider),
        );
    }
    pub(crate) fn interactive(&self, r: Rect) -> bool {
        !self.moving
            && self.ui.opacity() >= 0.5
            && self.ui.is_enabled()
            && self.r.expand(0.5).contains_rect(r)
    }
    pub(crate) fn button(&mut self, key: &str, r: Rect, tip: &str) -> bool {
        if !self.interactive(r) {
            return false;
        }
        super::super::platform_describe(self.ui, r, tip);
        let res = self
            .ui
            .interact(r, Id::new(("nav", key)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tip));
        let hover = slide(
            self.ui,
            res.id.with("hover"),
            res.hovered(),
            self.static_buttons || self.moving,
        );
        if hover > 0. || res.is_pointer_button_down_on() {
            let opacity = if res.is_pointer_button_down_on() {
                0.23
            } else {
                hover * 0.09
            };
            self.ui
                .painter()
                .rect_filled(r, 14, self.p.text.gamma_multiply(opacity));
        }
        if res.has_focus() {
            self.ui.painter().rect_stroke(
                r,
                14,
                Stroke::new(2_f32, self.p.blue),
                StrokeKind::Inside,
            );
        }
        #[cfg(debug_assertions)]
        trace::button(key, &res);
        res.clicked()
    }
    pub(crate) fn tool(&mut self, x: f32, icon: Icon, tip: &str, on: bool, enabled: bool) -> bool {
        let r = self.slot(x, 32.);

        let clicked = enabled && self.button(&format!("tool-{x}"), r, tip);
        let on = on
            || (icon == Icon::Camera
                && enabled
                && self.ui.input(|i| {
                    i.pointer.primary_down()
                        && i.pointer.interact_pos().is_some_and(|pos| r.contains(pos))
                }));
        #[cfg(debug_assertions)]
        trace::tool(icon, on, enabled && self.interactive(r));
        if on {
            self.ui.painter().rect_filled(r, 12, self.p.tab_active);
        }
        let color = if !enabled {
            self.p.muted
        } else if on {
            self.p.blue
        } else {
            self.p.text
        };
        let down = enabled
            && self.ui.input(|i| {
                i.pointer.primary_down()
                    && i.pointer.interact_pos().is_some_and(|pos| r.contains(pos))
            });
        let press = self.ui.ctx().animate_bool_with_time(
            Id::new(("press", x.to_bits())),
            down,
            if self.static_buttons || self.moving {
                0.
            } else {
                0.08
            },
        );
        let size = if self.static_buttons || self.moving {
            20.
        } else {
            20. - 0.6 * press
        };
        if matches!(icon, Icon::Pause | Icon::Play) && !self.static_icons && !self.moving {
            let mix = self.ui.ctx().animate_bool_with_time(
                Id::new("pause-icon"),
                icon == Icon::Play,
                0.12,
            );
            if mix < 1. {
                Icon::Pause.paint(self.ui, r.center(), color.gamma_multiply(1. - mix), size);
            }
            if mix > 0. {
                Icon::Play.paint(self.ui, r.center(), color.gamma_multiply(mix), size);
            }
        } else {
            icon.paint(self.ui, r.center(), color, size);
        }
        clicked
    }
    pub(crate) fn spinner(&self, x: f32) {
        let angle = if self.reduce {
            0.
        } else {
            crate::ui::repaint::rate(self.ui.ctx(), 30.);
            self.ui.input(|i| i.time.fract() as f32) * std::f32::consts::TAU
        };
        Icon::Loader.paint_rotated(self.ui, self.at(x), self.p.blue, 20., angle);
    }
    pub(crate) fn fold(&mut self, a: &mut State) {
        let x = self.r.width() - 23.;
        let tip = if a.folded {
            a.prefs.lang.text().expand
        } else {
            a.prefs.lang.text().collapse
        };
        if a.countdown.is_some() || a.starting() {
            Icon::ChevronLeft.paint(self.ui, self.at(x), self.p.text, 20.);
            return;
        }
        if self.button("fold", self.slot(x, 32.), tip) {
            a.folded = !a.folded;
            a.panel = Panel::None;
            a.idle_since = None;
        }
        let turn = slide(
            self.ui,
            Id::new("fold.angle"),
            a.folded,
            self.static_icons || self.moving,
        );
        Icon::ChevronLeft.paint_rotated(
            self.ui,
            self.at(x),
            self.p.text,
            20.,
            turn * std::f32::consts::PI,
        );
    }
    pub(crate) fn utilities(&mut self, a: &mut State, x: f32) {
        let t = a.prefs.lang.text();
        for (dx, icon, tip, panel) in [
            (0., Icon::Folder, t.folders, Panel::FolderMenu),
            (36., Icon::Settings, t.options, Panel::Settings),
        ] {
            if self.tool(x + dx, icon, tip, a.panel == panel, true) {
                a.panel(panel);
            }
            if panel == Panel::Settings && a.update.has_update() {
                Icon::Download.paint(
                    self.ui,
                    self.at(x + dx + 9.) + vec2(0., -9.),
                    self.p.blue,
                    10.,
                );
            }
        }
    }
}

pub(crate) fn record_tip(a: &State, t: &crate::i18n::Text) -> String {
    let count = a.prefs.export.applied_outputs();
    if count > 1 {
        format!("{} · {count} {}", t.record, a.prefs.lang.text().outputs)
    } else {
        t.record.to_owned()
    }
}

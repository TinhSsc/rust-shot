use super::kinds::*;
use super::state::*;
#[cfg(debug_assertions)]
use super::trace;
use super::{controls, panels, tooltip_describe};
use crate::core::theme;
use eframe::egui::*;
use std::sync::Arc;

pub(super) const PANEL_OPEN_SEC: f32 = 0.25;
pub(super) const PANEL_CLOSE_SEC: f32 = 0.22;
pub(super) const CARD_OPEN_SEC: f32 = 0.25;
pub(super) const PANEL_SLIDE_PX: f32 = 8.;

pub fn setup(ctx: &Context) {
    theme::install(ctx);
}
pub(crate) fn hit(ui: &mut Ui, r: Rect, label: &str, p: &theme::Palette) -> Response {
    tooltip_describe(ui, r, label);
    let res = ui
        .interact(r, ui.next_auto_id(), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    ui.skip_ahead_auto_ids(1);
    res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    if res.is_pointer_button_down_on() {
        let rad = if r.width() < 40. { r.height() / 2. } else { 8. };
        ui.painter().rect_filled(r.shrink(1.5), rad as u8, p.well);
    }
    if res.has_focus() {
        ui.painter().rect_stroke(
            r,
            (r.height() / 2.).min(255.) as u8,
            Stroke::new(2_f32, p.focus),
            StrokeKind::Inside,
        );
    }
    res
}
pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub(crate) fn label(ui: &Ui, p: Pos2, align: Align2, txt: &str, size: f32, color: Color32) {
    ui.painter()
        .text(p, align, txt, FontId::proportional(size), color);
}
pub(crate) fn slide(ui: &Ui, id: Id, active: bool, instant: bool) -> f32 {
    if instant {
        if active {
            1.
        } else {
            0.
        }
    } else {
        ui.ctx().animate_bool_with_time(id, active, 0.19)
    }
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct Tween {
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) start: f64,
}
#[cfg(test)]
impl Tween {
    pub(super) fn sample(self, now: f64) -> f32 {
        let t = ((now - self.start) / if self.to > self.from { 0.25 } else { 0.22 }).clamp(0., 1.)
            as f32;
        self.from + (self.to - self.from) * t * t * (3. - 2. * t)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NavTween {
    from: f32,
    to: f32,
    start: f64,
    duration: f64,
    slope: f32,
    end_slope: f32,
}
impl NavTween {
    pub(super) fn settled(value: f32, now: f64) -> Self {
        Self {
            from: value,
            to: value,
            start: now,
            duration: 0.,
            slope: 0.,
            end_slope: 0.,
        }
    }
    pub(super) fn retarget(from: f32, to: f32, now: f64, velocity: f32) -> Self {
        let delta = to - from;
        if delta.abs() <= 0.001 {
            return Self::settled(to, now);
        }
        let duration = if delta > 0. {
            PANEL_OPEN_SEC as f64
        } else {
            PANEL_CLOSE_SEC as f64
        };
        let monotone = 3. * delta / duration as f32;
        let slope = if delta > 0. {
            velocity.clamp(0., monotone)
        } else {
            velocity.clamp(monotone, 0.)
        };
        Self {
            from,
            to,
            start: now,
            duration,
            slope,
            end_slope: 0.,
        }
    }
    /// Retarget while continuing from the current velocity. `end_slope`
    /// carries the direction's easing: 0. for ease-out, signed peak for ease-in.
    pub(super) fn retarget_eased(
        from: f32,
        to: f32,
        now: f64,
        velocity: f32,
        end_slope: f32,
    ) -> Self {
        let delta = to - from;
        if delta.abs() <= 0.001 {
            return Self::settled(to, now);
        }
        let duration = if delta > 0. {
            PANEL_OPEN_SEC as f64
        } else {
            PANEL_CLOSE_SEC as f64
        };
        let limit = 3. * delta.abs() / duration as f32;
        let slope = if delta > 0. && velocity.abs() < 0.01 {
            limit
        } else {
            velocity.clamp(-limit, limit)
        };
        Self {
            from,
            to,
            start: now,
            duration,
            slope,
            end_slope,
        }
    }
    fn t(&self, now: f64) -> f32 {
        if self.duration <= 0. {
            1.
        } else {
            ((now - self.start) / self.duration).clamp(0., 1.) as f32
        }
    }
    pub(super) fn sample(&self, now: f64) -> f32 {
        let t = self.t(now);
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2. * t3 - 3. * t2 + 1.;
        let h10 = t3 - 2. * t2 + t;
        let h01 = -2. * t3 + 3. * t2;
        let h11 = t3 - t2;
        self.from * h00
            + self.slope * self.duration as f32 * h10
            + self.to * h01
            + self.end_slope * self.duration as f32 * h11
    }
    pub(super) fn velocity(&self, now: f64) -> f32 {
        if self.duration <= 0. || self.t(now) >= 1. {
            return 0.;
        }
        let t = self.t(now);
        let t2 = t * t;
        let dh00 = 6. * t2 - 6. * t;
        let dh10 = 3. * t2 - 4. * t + 1.;
        let dh01 = -6. * t2 + 6. * t;
        let dh11 = 3. * t2 - 2. * t;
        let scale = 1. / self.duration as f32;
        (self.from * dh00
            + self.slope * self.duration as f32 * dh10
            + self.to * dh01
            + self.end_slope * self.duration as f32 * dh11)
            * scale
    }
    pub(super) fn is_settled(&self, now: f64) -> bool {
        self.duration <= 0. || now - self.start >= self.duration
    }
}
pub(crate) fn reset_animation(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove::<NavTween>(Id::new("nav.width"));
        d.remove::<NavTween>(Id::new("panel.tween"));
        d.remove::<PanelPaint>(Id::new("panel-paint"));
        d.remove::<(f32, f32, f32, bool)>(Id::new("panel-size"));
    });
}
pub(super) fn animated_width(ctx: &Context, target: f32, instant: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let id = Id::new("nav.width");
    let mut tween = ctx.data(|d| d.get_temp::<NavTween>(id));
    if instant {
        tween = Some(NavTween::settled(target, now));
    } else {
        let current = tween.unwrap_or_else(|| NavTween::settled(target, now));
        let x = current.sample(now);
        tween = Some(if (target - current.to).abs() > 0.001 {
            let velocity = current.velocity(now);
            NavTween::retarget(x, target, now, velocity)
        } else {
            current
        });
    }
    let t = tween.unwrap();
    ctx.data_mut(|d| d.insert_temp(id, t));
    let width = t.sample(now);
    if !t.is_settled(now) {
        crate::ui::repaint::now(ctx);
    }
    width
}

pub(super) fn panel_instant(reduced: bool, card: bool, menus: bool, toast: bool) -> bool {
    reduced || if card { !toast } else { !menus }
}

pub(super) fn panel_slide_y(fade: f32) -> f32 {
    PANEL_SLIDE_PX * (1. - fade.clamp(0., 1.))
}

pub(super) fn animated_panel(ctx: &Context, open: bool, instant: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let id = Id::new("panel.tween");
    let target = if open { 1. } else { 0. };
    let mut tween = ctx.data(|d| d.get_temp::<NavTween>(id));
    if instant {
        tween = Some(NavTween::settled(target, now));
    } else {
        let current = tween.unwrap_or_else(|| NavTween::settled(0., now));
        let value = current.sample(now).clamp(0., 1.);
        tween = Some(if (target - current.to).abs() > 0.001 {
            let velocity = current.velocity(now);
            let end_slope = if open { 0. } else { -3. / PANEL_CLOSE_SEC };
            NavTween::retarget_eased(value, target, now, velocity, end_slope)
        } else {
            current
        });
    }
    let t = tween.unwrap();
    ctx.data_mut(|d| d.insert_temp(id, t));
    let value = t.sample(now).clamp(0., 1.);
    if !t.is_settled(now) {
        crate::ui::repaint::now(ctx);
    }
    value
}
#[derive(Clone)]
pub(crate) struct PanelPaint {
    origin: Pos2,
    opacity: f32,
    card: bool,
    shapes: Arc<Vec<epaint::ClippedShape>>,
}
pub fn render(app: &mut State, ctx: &Context, nav: Rect, panel: Option<Rect>) -> Option<Command> {
    let (p, reduced) = (
        theme::active(ctx),
        app.prefs.reduced_motion() || app.moving_nav,
    );
    #[cfg(debug_assertions)]
    trace::begin(app, nav, panel);
    let initial = app.panel;
    let card = app.notice_open() || app.confirm_open();
    let mut action = None;
    CentralPanel::default()
        .frame(Frame::new().fill(Color32::TRANSPARENT))
        .show(ctx, |ui| {
            if nav.is_positive() {
                ui.painter().rect_filled(
                    nav.translate(vec2(0., 2.)),
                    theme::BAR_RADIUS as u8,
                    p.shadow,
                );
                ui.painter()
                    .rect_filled(nav, theme::BAR_RADIUS as u8, p.surface);
                action = controls::row(ui, app, nav, &p);
            }
            #[cfg(debug_assertions)]
            trace::finish();
            if let Some(r) = panel {
                if initial != app.panel {
                    crate::ui::repaint::now(ctx);
                    return;
                }
                let cache = Id::new("panel-paint");
                let closing = !card && initial == Panel::None;
                let last = if closing {
                    ctx.data(|d| d.get_temp::<PanelPaint>(cache))
                } else {
                    None
                };
                let cached_card = last.as_ref().map_or(card, |paint| paint.card);
                let instant = panel_instant(
                    reduced,
                    cached_card,
                    app.prefs.effects.menus,
                    app.prefs.effects.toast,
                );
                let fade = animated_panel(ctx, !closing, instant);
                if closing {
                    if let Some(last) = last {
                        let delta = r.min - last.origin + vec2(0., panel_slide_y(fade));
                        for item in last.shapes.iter() {
                            let mut shape = item.shape.clone();
                            shape.translate(delta);
                            let mut painter =
                                ui.painter().with_clip_rect(item.clip_rect.translate(delta));
                            painter.set_opacity((fade / last.opacity.max(0.001)).min(1.));
                            painter.add(shape);
                        }
                    }
                    return;
                }
                let layer = ui.layer_id();
                let first = ctx.graphics(|g| g.get(layer).map_or(0, |l| l.next_idx().0));
                let progress = if app.notice_open() && app.prefs.effects.toast && !reduced {
                    app.notice_at.map_or(1., |at| {
                        (at.elapsed().as_secs_f32() / CARD_OPEN_SEC).min(1.)
                    })
                } else {
                    1.
                };
                if progress < 1. {
                    crate::ui::repaint::now(ctx);
                }
                let r = r.translate(vec2(0., panel_slide_y(fade)));
                let fade = fade * progress;
                ui.set_opacity(fade);
                let body = if card { r } else { r.shrink(1.) };
                ui.painter().rect_filled(
                    body,
                    if card { 16 } else { theme::PANEL_RADIUS as u8 },
                    p.surface,
                );
                if !card {
                    ui.painter().rect_stroke(
                        body,
                        (theme::PANEL_RADIUS - 1.) as u8,
                        Stroke::new(1_f32, p.edge),
                        StrokeKind::Inside,
                    );
                }
                let inset = if card { 0. } else { 14. };
                ui.scope_builder(UiBuilder::new().max_rect(r.shrink(inset)), |ui| {
                    ui.set_clip_rect(r.shrink(8.));
                    ui.set_opacity(fade);
                    theme::style_panel(ui, reduced || !app.prefs.effects.buttons);
                    action = panels::render(ui, app).or(action.take());
                });
                let cacheable = if card {
                    app.prefs.effects.toast
                } else {
                    app.prefs.effects.menus
                };
                if cacheable && !reduced {
                    let shapes = ctx.graphics(|g| {
                        g.get(layer)
                            .map(|l| l.all_entries().skip(first).cloned().collect())
                            .unwrap_or_default()
                    });
                    ctx.data_mut(|d| {
                        d.insert_temp(
                            cache,
                            PanelPaint {
                                origin: r.min,
                                opacity: fade,
                                card,
                                shapes: Arc::new(shapes),
                            },
                        )
                    });
                }
            }
        });
    action
}

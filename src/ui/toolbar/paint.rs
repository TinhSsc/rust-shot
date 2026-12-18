use super::kinds::*;
use super::state::*;
#[cfg(debug_assertions)]
use super::trace;
use super::{controls, panels, tooltip_describe};
use crate::core::theme;
use eframe::egui::*;
use std::sync::Arc;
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

#[derive(Clone, Copy)]
pub(crate) struct Tween {
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) start: f64,
}
impl Tween {
    pub(super) fn sample(self, now: f64) -> f32 {
        let t = ((now - self.start) / if self.to > self.from { 0.25 } else { 0.22 }).clamp(0., 1.)
            as f32;
        self.from + (self.to - self.from) * t * t * (3. - 2. * t)
    }
}
pub(super) fn animated_width(ctx: &Context, target: f32, instant: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let id = Id::new("nav.width");
    let init = Tween {
        from: target,
        to: target,
        start: now,
    };
    let mut tween = ctx.data(|d| d.get_temp::<Tween>(id)).unwrap_or(init);
    if instant {
        tween = init
    } else if target != tween.to {
        tween = Tween {
            from: tween.sample(now),
            ..init
        };
    }
    ctx.data_mut(|d| d.insert_temp(id, tween));
    let width = tween.sample(now);
    if (width - target).abs() > 0.01 {
        ctx.request_repaint();
    }
    width
}
#[derive(Clone)]
pub(crate) struct PanelPaint {
    origin: Pos2,
    opacity: f32,
    shapes: Arc<Vec<epaint::ClippedShape>>,
}
pub fn render(app: &mut State, ctx: &Context, nav: Rect, panel: Option<Rect>) -> Option<Command> {
    let p = theme::palette(ctx.style().visuals.dark_mode);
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
                if app.moving_nav || initial != app.panel {
                    ctx.request_repaint();
                    return;
                }
                let cache = Id::new("panel-paint");
                let closing = !card && initial == Panel::None;
                let fade = if card || !app.prefs.effects.menus || app.prefs.reduce_motion {
                    1.
                } else {
                    ctx.animate_bool_with_time(Id::new("panel-fade"), !closing, 0.14)
                };
                if closing {
                    if let Some(last) = ctx.data(|d| d.get_temp::<PanelPaint>(cache)) {
                        let delta = r.min - last.origin;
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
                let progress =
                    if app.notice_open() && app.prefs.effects.toast && !app.prefs.reduce_motion {
                        app.notice_at
                            .map_or(1., |at| (at.elapsed().as_secs_f32() / 0.18).min(1.))
                    } else {
                        1.
                    };
                if progress < 1. {
                    ctx.request_repaint();
                }
                let r = r.translate(vec2(
                    0.,
                    if card {
                        8. * (1. - progress)
                    } else {
                        4. * (1. - fade)
                    },
                ));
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
                    theme::style_panel(ui, app.prefs.reduce_motion || !app.prefs.effects.buttons);
                    action = panels::render(ui, app).or(action.take());
                });
                if !card && app.prefs.effects.menus && !app.prefs.reduce_motion {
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
                                shapes: Arc::new(shapes),
                            },
                        )
                    });
                }
            }
        });
    action
}

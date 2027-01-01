use super::kinds::*;
use super::motion;
pub(crate) use super::motion::NavTween;
use super::state::*;
#[cfg(debug_assertions)]
use super::trace;
use super::{controls, panels, tooltip_describe, Icon};
use crate::core::theme;
use eframe::egui::*;
use std::sync::Arc;

pub(crate) use super::motion::PANEL_SLIDE_PX;

pub fn setup(ctx: &Context) {
    theme::install(ctx);
}
pub(crate) fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    r: Rect,
    label: &str,
    p: &theme::Palette,
    size: f32,
) -> Response {
    let btn = hit(ui, r, label, p);
    icon.paint_motion(
        ui,
        btn.id,
        r.center(),
        if btn.hovered() { p.text } else { p.muted },
        size,
        btn.hovered(),
        btn.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    btn
}
pub(crate) fn icon_menu_button<R>(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    size: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let resp = ui.menu_image_button(icon.button_image(ui.ctx(), size), add_contents);
    tooltip_describe(ui, resp.response.rect, label);
    resp.response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    resp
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
        let t = ((now - self.start) / motion::BASE as f64).clamp(0., 1.) as f32;
        self.from + (self.to - self.from) * motion::ease_out(t)
    }
}

/// Stops panel fade/replay and drops cached panel geometry while a photo is
/// being captured. The next render must not draw or replay the old panel.
fn capture_panel(app: &State, ctx: &Context, panel: Option<Rect>) -> (Option<Rect>, PanelKey) {
    if app.capture_clean {
        clear_panel_capture(ctx);
        (None, app.panel_key())
    } else {
        (panel, app.panel_key())
    }
}

pub(crate) fn clear_panel_capture(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove::<NavTween>(Id::new("panel.tween"));
        d.remove::<PanelPaint>(Id::new("panel-paint"));
        d.remove::<PanelSize>(Id::new("panel-size"));
    });
}

pub(crate) fn reset_animation(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove::<NavTween>(Id::new("nav.width"));
        d.remove::<NavTween>(Id::new("panel.tween"));
        d.remove::<NavTween>(Id::new("nav.tab.pos"));
        d.remove::<NavTween>(Id::new("nav.tab.lit"));
        d.remove::<NavTween>(Id::new(("nav.fold", 0)));
        d.remove::<NavTween>(Id::new(("nav.fold", 1)));
        d.remove::<NavTween>(Id::new("nav.gear"));
        d.remove::<PanelPaint>(Id::new("panel-paint"));
        d.remove::<PanelSize>(Id::new("panel-size"));
    });
    motion::bump_generation(ctx);
}
pub(super) fn animated_row_width(ctx: &Context, state: &State, instant: bool) -> f32 {
    let recording = state.recording_row();
    let changed = ctx.data_mut(|data| {
        let id = Id::new("nav.recording-row");
        let previous = data.get_temp::<bool>(id);
        data.insert_temp(id, recording);
        previous.is_some_and(|old| old != recording)
    });
    if changed {
        reset_animation(ctx);
        crate::ui::repaint::now(ctx);
    }
    animated_width(ctx, state.target_width(), instant)
}

pub(super) fn animated_width(ctx: &Context, target: f32, instant: bool) -> f32 {
    motion::tween_to(ctx, Id::new("nav.width"), target, target, instant)
}

pub(super) fn panel_instant(reduced: bool, card: bool, menus: bool, toast: bool) -> bool {
    reduced || if card { !toast } else { !menus }
}

pub(super) fn panel_slide_y(fade: f32) -> f32 {
    PANEL_SLIDE_PX * (1. - fade.clamp(0., 1.))
}

pub(super) fn animated_panel(ctx: &Context, open: bool, instant: bool) -> f32 {
    let target = if open { 1. } else { 0. };
    motion::tween_to(ctx, Id::new("panel.tween"), target, 0., instant).clamp(0., 1.)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PanelKey {
    pub(crate) kind: u8,
    pub(crate) id: u64,
    pub(crate) card: bool,
}
impl PanelKey {
    pub(crate) const NONE: Self = Self {
        kind: 0,
        id: 0,
        card: false,
    };
    pub(crate) fn is_open(self) -> bool {
        self.kind != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PanelSize {
    pub(crate) width: f32,
    pub(crate) anchor: f32,
    pub(crate) height: f32,
    pub(crate) card: bool,
}

#[derive(Clone)]
pub(crate) struct PanelPaint {
    origin: Pos2,
    opacity: f32,
    card: bool,
    key: PanelKey,
    shapes: Arc<Vec<epaint::ClippedShape>>,
}

fn replay(ui: &Ui, last: &PanelPaint, r: Rect, fade: f32) {
    if fade <= 0. {
        return;
    }
    let delta = r.min - last.origin + vec2(0., panel_slide_y(fade));
    let factor = (fade / last.opacity.max(0.001)).clamp(0., 1.);
    for item in last.shapes.iter() {
        let mut shape = item.shape.clone();
        shape.translate(delta);
        let mut painter = ui.painter().with_clip_rect(item.clip_rect.translate(delta));
        painter.set_opacity(factor);
        painter.add(shape);
    }
}

pub fn render(app: &mut State, ctx: &Context, nav: Rect, panel: Option<Rect>) -> Option<Command> {
    let (p, reduced) = (
        theme::active(ctx),
        app.prefs.reduced_motion() || app.moving_nav,
    );
    let (panel, initial_key) = capture_panel(app, ctx, panel);
    #[cfg(debug_assertions)]
    trace::begin(app, nav, panel);
    let mut action = None;
    CentralPanel::default()
        .frame(Frame::new().fill(Color32::TRANSPARENT))
        .show(ctx, |ui| {
            if nav.is_positive() {
                let radius = if app.prefs.nav_dock == crate::settings::preferences::NavDock::Taskbar
                {
                    theme::TASKBAR_RADIUS as u8
                } else {
                    theme::BAR_RADIUS as u8
                };
                ui.painter().add(p.elevation(3).as_shape(nav, radius));
                ui.painter()
                    .rect(nav, radius, p.surface, (1., p.edge), StrokeKind::Inside);
                action = controls::row(ui, app, nav, &p);
            }
            #[cfg(debug_assertions)]
            trace::finish();
            let current_key = app.panel_key();
            let now_open = current_key.is_open();
            let Some(r) = panel else {
                if initial_key != current_key {
                    crate::ui::repaint::now(ctx);
                }
                return;
            };
            let cache = Id::new("panel-paint");
            let last = ctx.data(|d| d.get_temp::<PanelPaint>(cache));
            let card = if now_open {
                current_key.card
            } else {
                last.as_ref().map_or(initial_key.card, |paint| paint.card)
            };
            let instant = panel_instant(
                reduced,
                card,
                app.prefs.effects.menus,
                app.prefs.effects.toast,
            );
            let fade = animated_panel(ctx, now_open, instant);
            if !now_open {
                if let Some(last) = last.as_ref() {
                    if !initial_key.is_open() || last.key == initial_key {
                        replay(ui, last, r, fade);
                    }
                }
                return;
            }
            if initial_key != current_key {
                if let Some(last) = last.as_ref().filter(|paint| paint.key != current_key) {
                    replay(ui, last, r, fade);
                }
                crate::ui::repaint::now(ctx);
                return;
            }
            let layer = ui.layer_id();
            let first = ctx.graphics(|g| g.get(layer).map_or(0, |l| l.next_idx().0));
            let r = r.translate(vec2(0., panel_slide_y(fade)));
            let alpha = fade.clamp(0., 1.);
            let draw_alpha = alpha.max(0.001);
            ui.set_opacity(draw_alpha);
            let body = if card { r } else { r.shrink(1.) };
            let radius = if card { 16 } else { theme::PANEL_RADIUS as u8 };
            ui.painter().rect_filled(body, radius, p.surface);
            if !card {
                ui.painter().rect_stroke(
                    body,
                    radius,
                    Stroke::new(1_f32, p.edge),
                    StrokeKind::Inside,
                );
            }
            let inset = if card { 0. } else { 14. };
            ui.scope_builder(UiBuilder::new().max_rect(r.shrink(inset)), |ui| {
                ui.set_clip_rect(r.shrink(8.));
                theme::style_panel(ui, reduced || !app.prefs.effects.buttons);
                action = panels::render(ui, app).or(action.take());
            });
            ui.set_opacity(1.);
            let cacheable = if card {
                app.prefs.effects.toast
            } else {
                app.prefs.effects.menus
            };
            if cacheable && !reduced && alpha > 0. {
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
                            opacity: draw_alpha,
                            card,
                            key: current_key,
                            shapes: Arc::new(shapes),
                        },
                    )
                });
            } else {
                ctx.data_mut(|d| d.remove::<PanelPaint>(cache));
            }
        });
    action
}

use super::{is_convex, sample, shape, span, SubPath};
use crate::core::icons::Icon;
use eframe::egui::emath::easing::cubic_out;
use eframe::egui::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FAST_SECS: f64 = 0.12;
const CLICK_SECS: f64 = 0.32;
const REVEAL_SECS: f64 = 0.22;
const REVEAL_ANGLE: f32 = -0.35;
const HOVER_ANGLE: f32 = -0.20;
const SWING_ANGLE: f32 = 0.28;

fn to_screen(pt: (f32, f32), center: Pos2, size: f32) -> Pos2 {
    let s = size / 24.0;
    pos2(center.x + (pt.0 - 12.0) * s, center.y + (pt.1 - 12.0) * s)
}

fn draw_items(ui: &Ui, items: &[SubPath], center: Pos2, color: Color32, size: f32, angle: f32) {
    let (sin_a, cos_a) = angle.sin_cos();
    for sp in items {
        if span(&sp.pts) < 0.02 {
            continue;
        }
        let width_px = sp.width * size / 24.0;
        let mut screen: Vec<Pos2> = sp
            .pts
            .iter()
            .map(|p| {
                let q = to_screen(*p, center, size);
                if angle.abs() < 1e-5 {
                    return q;
                }
                let dx = q.x - center.x;
                let dy = q.y - center.y;
                pos2(
                    center.x + dx * cos_a - dy * sin_a,
                    center.y + dx * sin_a + dy * cos_a,
                )
            })
            .collect();
        if sp.fill > 0.01 && sp.closed && is_convex(&sp.pts) {
            ui.painter().add(Shape::convex_polygon(
                screen.clone(),
                color.gamma_multiply(sp.fill),
                Stroke::NONE,
            ));
        } else if sp.closed && !screen.is_empty() {
            screen.push(screen[0]);
        }
        if width_px > 0.01 && screen.len() >= 2 {
            ui.painter()
                .add(Shape::line(screen.clone(), Stroke::new(width_px, color)));
            if !sp.closed && sp.round {
                let r = width_px * 0.5;
                ui.painter().add(Shape::circle_filled(screen[0], r, color));
                ui.painter().add(Shape::circle_filled(
                    *screen.last().unwrap_or(&center),
                    r,
                    color,
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_angle(
    ui: &Ui,
    from: Icon,
    to: Icon,
    t: f32,
    center: Pos2,
    color: Color32,
    size: f32,
    angle: f32,
) {
    let t = t.clamp(0.0, 1.0);
    let at_rest = |icon: Icon| {
        if angle.abs() > 1e-4 {
            icon.paint_rotated(ui, center, color, size, angle);
        } else {
            icon.paint(ui, center, color, size);
        }
    };
    if t <= 0.0 || from == to {
        at_rest(from);
        return;
    }
    if t >= 1.0 {
        at_rest(to);
        return;
    }
    #[cfg(debug_assertions)]
    crate::core::trace::icon(to, center, ui.opacity(), color.a());
    if shape(from).paths.is_empty() || shape(to).paths.is_empty() {
        from.paint(ui, center, color.gamma_multiply(1.0 - t), size);
        to.paint(ui, center, color.gamma_multiply(t), size);
        return;
    }
    let items = sample(from, to, t);
    draw_items(ui, &items, center, color, size, angle);
}

pub(crate) fn paint(
    ui: &Ui,
    from: Icon,
    to: Icon,
    t: f32,
    center: Pos2,
    color: Color32,
    size: f32,
) {
    paint_angle(ui, from, to, t, center, color, size, 0.0);
}

#[derive(Clone, Copy)]
struct Track {
    from: Icon,
    to: Icon,
    start: f64,
}

fn progress(track: Track, now: f64) -> (f32, f32) {
    let u = ((now - track.start) / FAST_SECS).clamp(0.0, 1.0) as f32;
    (u, cubic_out(u))
}

#[allow(clippy::too_many_arguments)]
fn draw_state(
    ui: &Ui,
    id: Id,
    icon: Icon,
    center: Pos2,
    color: Color32,
    size: f32,
    extra_angle: f32,
    instant: bool,
) {
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    let mut track = ctx.data(|d| d.get_temp::<Track>(id)).unwrap_or(Track {
        from: icon,
        to: icon,
        start: now,
    });
    if instant {
        track = Track {
            from: icon,
            to: icon,
            start: now,
        };
        ctx.data_mut(|d| d.insert_temp(id, track));
    } else if track.to != icon {
        if icon == track.from {
            let (_, eased) = progress(track, now);
            let remaining = (1.0 - eased).clamp(0.0, 1.0);
            let u_next = 1.0 - (1.0 - remaining).powf(1.0 / 3.0);
            track = Track {
                from: track.to,
                to: icon,
                start: now - u_next as f64 * FAST_SECS,
            };
        } else {
            track = Track {
                from: track.to,
                to: icon,
                start: now,
            };
        }
        ctx.data_mut(|d| d.insert_temp(id, track));
    }
    let (u, eased) = progress(track, now);
    if u >= 1.0 || track.from == track.to {
        if extra_angle.abs() > 1e-4 {
            icon.paint_rotated(ui, center, color, size, extra_angle);
        } else {
            icon.paint(ui, center, color, size);
        }
    } else {
        ctx.request_repaint();
        paint_angle(
            ui,
            track.from,
            track.to,
            eased,
            center,
            color,
            size,
            extra_angle,
        );
    }
}

/// Chuyển trạng thái: icon đổi thì morph từ icon cũ sang icon mới, đảo chiều mượt.
pub(crate) fn paint_state(
    ui: &Ui,
    id: Id,
    icon: Icon,
    center: Pos2,
    color: Color32,
    size: f32,
    instant: bool,
) {
    draw_state(ui, id, icon, center, color, size, 0.0, instant);
}

fn click_angle(icon: Icon, u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    match icon {
        Icon::Reset | Icon::Loader => -TAU * cubic_out(u),
        Icon::Settings => FRAC_PI_2 * cubic_out(u),
        _ => SWING_ANGLE * (PI * u).sin(),
    }
}

/// Hiệu ứng cho icon tương tác: hover nghiêng nhẹ, bấm có nhịp tại chỗ (quay về hoặc xoay),
/// cộng góc bổ sung từ trạng thái (ví dụ gear mở panel) và morph nếu icon đổi.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_motion(
    ui: &Ui,
    id: Id,
    icon: Icon,
    center: Pos2,
    color: Color32,
    size: f32,
    hovered: bool,
    clicked: bool,
    extra_angle: f32,
    instant: bool,
) {
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    if clicked && !instant {
        ctx.data_mut(|d| d.insert_temp(id.with("click"), now));
    }
    let hover_t = if instant {
        0.0
    } else {
        ctx.animate_bool_with_time_and_easing(
            id.with("hover"),
            hovered,
            FAST_SECS as f32,
            cubic_out,
        )
    };
    let mut angle = HOVER_ANGLE * hover_t;
    if !instant {
        if let Some(start) = ctx.data(|d| d.get_temp::<f64>(id.with("click"))) {
            let u = (now - start) as f32 / CLICK_SECS as f32;
            if u < 1.0 {
                ctx.request_repaint();
                angle += click_angle(icon, u);
            }
        }
    }
    draw_state(
        ui,
        id,
        icon,
        center,
        color,
        size,
        angle + extra_angle,
        instant,
    );
}

/// Tại chỗ: icon quay vào từ góc nhỏ về 0 một lần khi xuất hiện (mỗi `id` một lần).
pub(crate) fn paint_reveal_once(
    ui: &Ui,
    id: Id,
    icon: Icon,
    center: Pos2,
    color: Color32,
    size: f32,
    instant: bool,
) {
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    let start = ctx.data(|d| d.get_temp::<f64>(id));
    let start = match start {
        Some(s) => s,
        None if instant => now - REVEAL_SECS,
        None => {
            ctx.data_mut(|d| d.insert_temp(id, now));
            now
        }
    };
    let u = ((now - start) / REVEAL_SECS).clamp(0.0, 1.0) as f32;
    if instant || u >= 1.0 {
        icon.paint(ui, center, color, size);
    } else {
        ctx.request_repaint();
        let angle = REVEAL_ANGLE * (1.0 - cubic_out(u));
        icon.paint_rotated(ui, center, color, size, angle);
    }
}

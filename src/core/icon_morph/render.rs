use super::{is_convex, sample, shape, span, SubPath};
use crate::core::icons::Icon;
use eframe::egui::emath::easing::cubic_out;
use eframe::egui::*;
use std::f32::consts::TAU;

const FAST_SECS: f64 = 0.12;
const TURN_SECS: f64 = 0.28;
const REVEAL_SECS: f64 = 0.22;
const REVEAL_ANGLE: f32 = -0.35;

fn to_screen(pt: (f32, f32), center: Pos2, size: f32) -> Pos2 {
    let s = size / 24.0;
    pos2(center.x + (pt.0 - 12.0) * s, center.y + (pt.1 - 12.0) * s)
}

fn draw_items(ui: &Ui, items: &[SubPath], center: Pos2, color: Color32, size: f32) {
    for sp in items {
        if span(&sp.pts) < 0.02 {
            continue;
        }
        let width_px = sp.width * size / 24.0;
        let mut screen: Vec<Pos2> = sp.pts.iter().map(|p| to_screen(*p, center, size)).collect();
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

pub(crate) fn paint(
    ui: &Ui,
    from: Icon,
    to: Icon,
    t: f32,
    center: Pos2,
    color: Color32,
    size: f32,
) {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 || from == to {
        from.paint(ui, center, color, size);
        return;
    }
    if t >= 1.0 {
        to.paint(ui, center, color, size);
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
    draw_items(ui, &items, center, color, size);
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

/// Chuyển trạng thái: icon đổi thì morph từ icon cũ sang icon mới, đảo chiều mượt;
/// trạng thái nghỉ và chế độ snap vẫn dùng texture raster.
pub(crate) fn paint_state(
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
        icon.paint(ui, center, color, size);
    } else {
        ctx.request_repaint();
        paint(ui, track.from, track.to, eased, center, color, size);
    }
}

/// Tại chỗ: một vòng xoay khi ngưới dùng kích hoạt lệnh (ví dụ bấm Reset), tự về hình gốc.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_turn_once(
    ui: &Ui,
    id: Id,
    icon: Icon,
    center: Pos2,
    color: Color32,
    size: f32,
    trigger: bool,
    instant: bool,
) {
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    if trigger && !instant {
        ctx.data_mut(|d| d.insert_temp(id, now));
    }
    let start = ctx.data(|d| d.get_temp::<f64>(id));
    let Some(start) = start else {
        icon.paint(ui, center, color, size);
        return;
    };
    let u = ((now - start) / TURN_SECS).clamp(0.0, 1.0) as f32;
    if instant || u >= 1.0 {
        icon.paint(ui, center, color, size);
    } else {
        ctx.request_repaint();
        let angle = -TAU * (1.0 - cubic_out(u));
        icon.paint_rotated(ui, center, color, size, angle);
    }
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

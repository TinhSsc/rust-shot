use super::*;

#[derive(Clone, Copy)]
struct CanvasView {
    canvas: Rect,
    draw: Rect,
    g: compose::Geometry,
    src: (u32, u32),
    csize: (u32, u32),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn handle(
    ui: &Ui,
    ed: &mut EditorState,
    rect: Rect,
    resp: &Response,
    left: bool,
    tex: &TextureHandle,
    src: (u32, u32),
    out: (u32, u32),
    alt: bool,
    bg_tex: &Option<TextureHandle>,
    p: &theme::Palette,
) {
    ui.painter().rect_filled(rect, 6, theme::preview_stage());
    let canvas = canvas_rect(if left { rect.shrink(7.) } else { rect }, out);
    let comp = ed.draft.comp();
    let csize = (
        canvas.width().max(2.) as u32,
        canvas.height().max(2.) as u32,
    );
    let g = compose::compute(src, csize, &comp);
    let draw = Rect::from_min_size(
        canvas.min + vec2(g.x as f32, g.y as f32),
        vec2(g.draw_w as f32, g.draw_h as f32),
    );

    if left {
        let wp = ui.painter().with_clip_rect(rect);
        wp.image(tex.id(), draw, uv(), theme::ghost_tint());
    }

    let cp = ui.painter().with_clip_rect(canvas);
    paint_composition(&cp, canvas, tex, src, csize, &comp, bg_tex.as_ref(), false);
    if left {
        paint_left_overlay(ui, ed, rect, canvas, draw, p);
    } else if ed.safe {
        paint_safe_overlay(&cp, canvas);
    }
    let view = CanvasView {
        canvas,
        draw,
        g,
        src,
        csize,
    };
    handle_drag(ed, resp, left, alt, &view);
    handle_hover(ui, ed, rect, left, &view);
}

fn paint_left_overlay(
    ui: &Ui,
    ed: &EditorState,
    rect: Rect,
    canvas: Rect,
    draw: Rect,
    p: &theme::Palette,
) {
    let cp = ui.painter().with_clip_rect(canvas);
    if ed.grid {
        let stroke = Stroke::new(0.75_f32, theme::grid_line());
        for f in [1.0 / 3.0, 2.0 / 3.0] {
            cp.line_segment(
                [
                    pos2(canvas.left() + f * canvas.width(), canvas.top()),
                    pos2(canvas.left() + f * canvas.width(), canvas.bottom()),
                ],
                stroke,
            );
            cp.line_segment(
                [
                    pos2(canvas.left(), canvas.top() + f * canvas.height()),
                    pos2(canvas.right(), canvas.top() + f * canvas.height()),
                ],
                stroke,
            );
        }
    }
    let wp = ui.painter().with_clip_rect(rect);
    wp.rect_stroke(canvas, 0, Stroke::new(3_f32, p.blue), StrokeKind::Inside);
    wp.rect_stroke(
        canvas,
        0,
        Stroke::new(1_f32, theme::handle_fill()),
        StrokeKind::Inside,
    );
    dashed(&wp, draw, theme::video_trace());
    for (a2, b2, u, v) in handles(draw) {
        let hr = Rect::from_center_size(pos2(u, v), vec2(7., 7.));
        wp.rect_filled(hr, 1, theme::handle_fill());
        wp.rect_stroke(hr, 1, Stroke::new(1_f32, p.blue), StrokeKind::Inside);
        let _ = (a2, b2);
    }
}

fn paint_safe_overlay(cp: &Painter, canvas: Rect) {
    let safe = Rect::from_min_size(
        pos2(
            canvas.left() + 0.06 * canvas.width(),
            canvas.top() + 0.11 * canvas.height(),
        ),
        vec2(0.76 * canvas.width(), 0.66 * canvas.height()),
    );
    let dim = theme::safe_dim();
    for r in [
        Rect::from_min_max(canvas.left_top(), pos2(canvas.right(), safe.top())),
        Rect::from_min_max(pos2(canvas.left(), safe.bottom()), canvas.right_bottom()),
        Rect::from_min_max(pos2(canvas.left(), safe.top()), safe.left_top()),
        Rect::from_min_max(safe.right_bottom(), pos2(canvas.right(), safe.bottom())),
    ] {
        cp.rect_filled(r, 0, dim);
    }
    dashed(cp, safe, theme::safe_line());
}

fn handle_drag(ed: &mut EditorState, resp: &Response, left: bool, alt: bool, view: &CanvasView) {
    let canvas = view.canvas;
    let draw = view.draw;
    let g = view.g;
    let comp = ed.draft.comp();
    if resp.drag_started() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let h = if left { hit_handle(draw, pos) } else { None };
            let (a2, b2) = h.unwrap_or((0, 0));
            ed.drag = Some(EditorDrag {
                a: a2,
                b: b2,
                offset: comp.offset,
                zoom: comp.zoom,
            });
        }
    }
    if resp.dragged() {
        if let Some(drag) = ed.drag {
            let d = resp.drag_delta();
            let mut c = ed.draft.comp();
            if drag.a == 0 && drag.b == 0 {
                let mut off = [
                    drag.offset[0] + d.x / canvas.width(),
                    drag.offset[1] + d.y / canvas.height(),
                ];
                if c.snap && !alt {
                    off = snap_offset(off, &g, canvas);
                }
                c.offset = [off[0].clamp(-100., 100.), off[1].clamp(-100., 100.)];
            } else {
                let w = g.draw_w as f32;
                let h = g.draw_h as f32;
                let denom = (drag.a as f32 * w).powi(2) + (drag.b as f32 * h).powi(2);
                if denom > 1.0 {
                    let f = 1.0 + 2.0 * (d.x * drag.a as f32 * w + d.y * drag.b as f32 * h) / denom;
                    c.zoom = clamp_zoom(drag.zoom * f);
                }
            }
            c.layout = FrameLayout::Free;
            ed.draft.set_comp(c);
        }
    }
    if resp.drag_stopped() {
        ed.drag = None;
    }
    if resp.double_clicked() {
        centre(ed);
    }
}

fn handle_hover(ui: &Ui, ed: &mut EditorState, rect: Rect, left: bool, view: &CanvasView) {
    let canvas = view.canvas;
    let draw = view.draw;
    let hover = ui.input(|i| i.pointer.hover_pos());
    if let Some(pos) = hover.filter(|pos| rect.contains(*pos)) {
        if left {
            let icon = if let Some((a2, b2)) = hit_handle(draw, pos) {
                match (a2 * b2 > 0, a2 * b2 < 0, a2 != 0) {
                    (true, _, _) => CursorIcon::ResizeNwSe,
                    (_, true, _) => CursorIcon::ResizeNeSw,
                    (_, _, true) => CursorIcon::ResizeHorizontal,
                    _ => CursorIcon::ResizeVertical,
                }
            } else {
                CursorIcon::Grab
            };
            ui.ctx().set_cursor_icon(icon);
        }
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.1 {
            wheel_zoom(ed, canvas, pos, scroll, view.src, view.csize);
        }
    }
}

pub(crate) fn snap_offset(off: [f32; 2], g: &compose::Geometry, canvas: Rect) -> [f32; 2] {
    let mut o = off;
    let cw = canvas.width();
    let ch = canvas.height();
    let wx = g.draw_w as f32;
    let wy = g.draw_h as f32;
    for (i, size, span) in [(0usize, wx, cw), (1, wy, ch)] {
        let cands = [0.0, (size / span - 1.0) / 2.0, (1.0 - size / span) / 2.0];
        let mut best = o[i];
        let mut best_d = 5.0;
        for c in cands {
            let d = (c - o[i]).abs() * span;
            if d < best_d {
                best_d = d;
                best = c;
            }
        }
        o[i] = best;
    }
    o
}

pub(crate) fn wheel_zoom(
    ed: &mut EditorState,
    canvas: Rect,
    pos: Pos2,
    dy: f32,
    src: (u32, u32),
    csize: (u32, u32),
) {
    let mut c = ed.draft.comp();
    let g = compose::compute(src, csize, &c);
    let s = (
        (pos.x - canvas.left() - g.x as f32) / g.scale as f32,
        (pos.y - canvas.top() - g.y as f32) / g.scale as f32,
    );
    let factor = (dy * 0.002).clamp(-0.25, 0.25).exp();
    c.zoom = clamp_zoom(c.zoom * factor);
    let g2 = compose::compute(src, csize, &c);
    let want_left = pos.x - canvas.left() - s.0 * g2.scale as f32;
    let want_top = pos.y - canvas.top() - s.1 * g2.scale as f32;
    c.offset = [
        ((want_left + g2.draw_w as f32 / 2.0 - canvas.width() / 2.0) / canvas.width())
            .clamp(-100., 100.),
        ((want_top + g2.draw_h as f32 / 2.0 - canvas.height() / 2.0) / canvas.height())
            .clamp(-100., 100.),
    ];
    c.layout = FrameLayout::Free;
    ed.draft.set_comp(c);
}

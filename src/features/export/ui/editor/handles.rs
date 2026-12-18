use super::*;

pub(crate) fn handles(draw: Rect) -> Vec<(i8, i8, f32, f32)> {
    let mut out = Vec::new();
    for a in [-1i8, 0, 1] {
        for b in [-1i8, 0, 1] {
            if a == 0 && b == 0 {
                continue;
            }
            let u = draw.left() + (a as f32 + 1.) / 2. * draw.width();
            let v = draw.top() + (b as f32 + 1.) / 2. * draw.height();
            out.push((a, b, u, v));
        }
    }
    out
}

pub(crate) fn hit_handle(draw: Rect, pos: Pos2) -> Option<(i8, i8)> {
    handles(draw)
        .into_iter()
        .find(|(_, _, u, v)| pos2(*u, *v).distance(pos) < 7.)
        .map(|(a, b, _, _)| (a, b))
}

pub(crate) fn dashed(painter: &Painter, rect: Rect, color: Color32) {
    let pts = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    painter.extend(Shape::dashed_line(&pts, Stroke::new(1_f32, color), 4., 3.));
}

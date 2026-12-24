use super::{geometry, Shape, SubPath, SAMPLES};
use resvg::{tiny_skia, usvg};

const QUAD_STEPS: usize = 12;
const CUBIC_STEPS: usize = 16;

pub(super) fn from_svg(svg: &str) -> Shape {
    let Ok(tree) = usvg::Tree::from_str(svg, &Default::default()) else {
        return Shape::default();
    };
    let mut paths = Vec::new();
    walk(tree.root(), &mut paths);
    paths.sort_by(|a, b| {
        geometry::polyline_len(&b.pts)
            .partial_cmp(&geometry::polyline_len(&a.pts))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Shape { paths }
}

fn walk(group: &usvg::Group, out: &mut Vec<SubPath>) {
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => walk(g, out),
            usvg::Node::Path(p) if p.is_visible() => path_strokes(p, out),
            _ => {}
        }
    }
}

fn to_local(transform: tiny_skia::Transform, p: tiny_skia::Point) -> (f32, f32) {
    let mut q = p;
    transform.map_point(&mut q);
    (q.x, q.y)
}

fn path_strokes(path: &usvg::Path, out: &mut Vec<SubPath>) {
    let width = path.stroke().map(|s| s.width().get()).unwrap_or(0.0);
    let fill = if path.fill().is_some() { 1.0 } else { 0.0 };
    if width <= 0.0 && fill <= 0.0 {
        return;
    }
    let round = path
        .stroke()
        .is_some_and(|s| s.linecap() == usvg::LineCap::Round);
    let transform = path.abs_transform();
    let mut cur: Vec<(f32, f32)> = Vec::new();
    let mut closed = false;
    for seg in path.data().segments() {
        match seg {
            tiny_skia::PathSegment::MoveTo(p) => {
                flush(&mut cur, closed, width, fill, round, out);
                closed = false;
                cur.push(to_local(transform, p));
            }
            tiny_skia::PathSegment::LineTo(p) => {
                cur.push(to_local(transform, p));
            }
            tiny_skia::PathSegment::QuadTo(p1, p2) => {
                let p1 = to_local(transform, p1);
                let p2 = to_local(transform, p2);
                let start = cur.last().copied().unwrap_or(p1);
                for k in 1..=QUAD_STEPS {
                    let t = k as f32 / QUAD_STEPS as f32;
                    let u = 1.0 - t;
                    cur.push((
                        u * u * start.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
                        u * u * start.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
                    ));
                }
            }
            tiny_skia::PathSegment::CubicTo(p1, p2, p3) => {
                let p1 = to_local(transform, p1);
                let p2 = to_local(transform, p2);
                let p3 = to_local(transform, p3);
                let start = cur.last().copied().unwrap_or(p1);
                for k in 1..=CUBIC_STEPS {
                    let t = k as f32 / CUBIC_STEPS as f32;
                    let u = 1.0 - t;
                    cur.push((
                        u * u * u * start.0
                            + 3.0 * u * u * t * p1.0
                            + 3.0 * u * t * t * p2.0
                            + t * t * t * p3.0,
                        u * u * u * start.1
                            + 3.0 * u * u * t * p1.1
                            + 3.0 * u * t * t * p2.1
                            + t * t * t * p3.1,
                    ));
                }
            }
            tiny_skia::PathSegment::Close => {
                closed = true;
                flush(&mut cur, closed, width, fill, round, out);
                cur.clear();
                closed = false;
            }
        }
    }
    flush(&mut cur, closed, width, fill, round, out);
}

fn flush(
    cur: &mut Vec<(f32, f32)>,
    closed: bool,
    width: f32,
    fill: f32,
    round: bool,
    out: &mut Vec<SubPath>,
) {
    if cur.len() >= 2 {
        let pts = geometry::resample(cur, closed);
        if pts.len() == SAMPLES {
            out.push(SubPath {
                pts,
                width,
                fill,
                closed,
                round,
            });
        }
    }
    cur.clear();
}

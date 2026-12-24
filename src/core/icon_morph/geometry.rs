use super::{Shape, SubPath, SAMPLES};

pub(super) fn polyline_len(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

/// Resample đều theo độ dài cung thành SAMPLES điểm (subpath kín khép vòng).
pub(super) fn resample(raw: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    if raw.len() < 2 {
        return Vec::new();
    }
    let mut pts = raw.to_vec();
    if closed {
        pts.push(raw[0]);
    }
    let mut cum = Vec::with_capacity(pts.len());
    let mut total = 0.0_f32;
    cum.push(0.0);
    for w in pts.windows(2) {
        total += dist(w[0], w[1]);
        cum.push(total);
    }
    if total < 1e-4 {
        return Vec::new();
    }
    let denom = if closed { SAMPLES } else { SAMPLES - 1 };
    let step = total / denom as f32;
    let mut out = Vec::with_capacity(SAMPLES);
    let mut seg = 0usize;
    for i in 0..SAMPLES {
        let d = (i as f32 * step).min(total);
        while seg + 1 < pts.len() - 1 && cum[seg + 1] < d {
            seg += 1;
        }
        let span = cum[seg + 1] - cum[seg];
        let f = if span > 1e-6 {
            (d - cum[seg]) / span
        } else {
            0.0
        };
        out.push((
            pts[seg].0 + (pts[seg + 1].0 - pts[seg].0) * f,
            pts[seg].1 + (pts[seg + 1].1 - pts[seg].1) * f,
        ));
    }
    out
}

pub(crate) fn span(pts: &[(f32, f32)]) -> f32 {
    if pts.is_empty() {
        return 0.0;
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (pts[0].0, pts[0].0, pts[0].1, pts[0].1);
    for p in pts {
        min_x = min_x.min(p.0);
        max_x = max_x.max(p.0);
        min_y = min_y.min(p.1);
        max_y = max_y.max(p.1);
    }
    (max_x - min_x).max(max_y - min_y)
}

pub(crate) fn is_convex(pts: &[(f32, f32)]) -> bool {
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let (mut pos, mut neg) = (false, false);
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let c = pts[(i + 2) % n];
        let ux = b.0 - a.0;
        let uy = b.1 - a.1;
        let vx = c.0 - b.0;
        let vy = c.1 - b.1;
        let cross = ux * vy - uy * vx;
        let scale = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
        if cross > 1e-3 * scale {
            pos = true;
        } else if cross < -1e-3 * scale {
            neg = true;
        }
        if pos && neg {
            return false;
        }
    }
    pos || neg
}

fn nearest_point_on(pts: &[(f32, f32)], target: (f32, f32)) -> (f32, f32) {
    pts.iter()
        .copied()
        .min_by(|a, b| {
            let da = dist(*a, target);
            let db = dist(*b, target);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(target)
}

fn degenerate_like(template: &SubPath, at: (f32, f32)) -> SubPath {
    SubPath {
        pts: vec![at; SAMPLES],
        width: template.width,
        fill: template.fill,
        closed: template.closed,
        round: template.round,
    }
}

fn align(src: &SubPath, dst: &SubPath) -> SubPath {
    let n = SAMPLES;
    let allow_offset = src.closed && dst.closed;
    let mut best: Vec<(f32, f32)> = dst.pts.clone();
    let mut best_cost = f32::MAX;
    let offsets: Vec<usize> = if allow_offset {
        (0..n).collect()
    } else {
        vec![0]
    };
    for off in offsets {
        for forward in [true, false] {
            let mut candidate = Vec::with_capacity(n);
            for j in 0..n {
                let idx = if forward {
                    (off + j) % n
                } else {
                    (off + n - (j % n)) % n
                };
                candidate.push(dst.pts[idx]);
            }
            let cost: f32 = src
                .pts
                .iter()
                .zip(&candidate)
                .map(|(a, b)| {
                    let dx = a.0 - b.0;
                    let dy = a.1 - b.1;
                    dx * dx + dy * dy
                })
                .sum();
            if cost < best_cost {
                best_cost = cost;
                best = candidate;
            }
        }
    }
    SubPath {
        pts: best,
        ..dst.clone()
    }
}

pub(super) struct Plan {
    a: Vec<SubPath>,
    b: Vec<SubPath>,
}

impl Plan {
    pub fn new(a_shape: &Shape, b_shape: &Shape) -> Self {
        let mut a: Vec<SubPath> = a_shape.paths.clone();
        let mut b: Vec<SubPath> = b_shape.paths.clone();
        let by_len = |x: &SubPath, y: &SubPath| {
            polyline_len(&y.pts)
                .partial_cmp(&polyline_len(&x.pts))
                .unwrap_or(std::cmp::Ordering::Equal)
        };
        a.sort_by(by_len);
        b.sort_by(by_len);
        let (la, lb) = (a.len(), b.len());
        let k = la.max(lb);
        let mut va = Vec::with_capacity(k);
        let mut vb = Vec::with_capacity(k);
        for i in 0..k {
            match (a.get(i), b.get(i)) {
                (Some(sa), Some(sb)) => {
                    va.push(sa.clone());
                    vb.push(align(sa, sb));
                }
                (None, Some(sb)) => {
                    let src = &a[i % la];
                    let at = nearest_point_on(&src.pts, sb.pts[0]);
                    va.push(degenerate_like(src, at));
                    vb.push(sb.clone());
                }
                (Some(sa), None) => {
                    let dst = &b[i % lb];
                    let at = nearest_point_on(&dst.pts, sa.pts[0]);
                    va.push(sa.clone());
                    vb.push(degenerate_like(dst, at));
                }
                (None, None) => break,
            }
        }
        Self { a: va, b: vb }
    }

    pub fn sample(&self, u: f32) -> Vec<SubPath> {
        let u = u.clamp(0.0, 1.0);
        self.a
            .iter()
            .zip(&self.b)
            .map(|(pa, pb)| SubPath {
                pts: pa
                    .pts
                    .iter()
                    .zip(&pb.pts)
                    .map(|(x, y)| (x.0 + (y.0 - x.0) * u, x.1 + (y.1 - x.1) * u))
                    .collect(),
                width: pa.width + (pb.width - pa.width) * u,
                fill: (pa.fill + (pb.fill - pa.fill) * u).clamp(0.0, 1.0),
                closed: if u < 0.5 { pa.closed } else { pb.closed },
                round: if u < 0.5 { pa.round } else { pb.round },
            })
            .collect()
    }
}

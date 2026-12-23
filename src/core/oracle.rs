//! Shared test-only oracle primitives: deterministic RNG, sequence shrinking,
//! rendered-frame diffing and animation motion oracles backed by `anim_metrics`.
//! Kept dependency-free so CI (`cargo test --locked`) runs them without extra setup.

use crate::core::anim_metrics::{analyze, Profile, ProfileKind, Sample, Severity};
use eframe::egui::{epaint, Context, FullOutput};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(crate) struct Rng {
    state: u64,
}

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "Rng::below requires non-zero bound");
        (self.next_u64() % n as u64) as usize
    }

    pub(crate) fn chance(&mut self, pct: u32) -> bool {
        self.below(100) < pct as usize
    }
}

/// Greedy ddmin-style sequence minimizer bounded by `max_evals` oracle calls.
/// Returns a subsequence that still satisfies `fails` whenever the original does.
pub(crate) fn shrink_sequence<T: Clone, F: FnMut(&[T]) -> bool>(
    original: &[T],
    max_evals: usize,
    fails: &mut F,
) -> Vec<T> {
    let mut best = original.to_vec();
    let mut evals = 0usize;
    let mut chunk = (best.len() / 2).max(1);
    while chunk >= 1 && evals < max_evals {
        let mut i = 0;
        let mut removed_any = false;
        while i < best.len() && evals < max_evals {
            let end = (i + chunk).min(best.len());
            let mut cand = Vec::with_capacity(best.len() - (end - i));
            cand.extend_from_slice(&best[..i]);
            cand.extend_from_slice(&best[end..]);
            evals += 1;
            if fails(&cand) {
                best = cand;
                removed_any = true;
            } else {
                i = end;
            }
        }
        if !removed_any {
            chunk /= 2;
        }
    }
    best
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HashDiff {
    pub frames: usize,
    pub changed_pairs: usize,
    pub distinct_states: usize,
    pub max_frozen_run: usize,
}

/// Consecutive rendered-frame comparison: counts real frame changes and the
/// longest run of identical adjacent frames (zero-diff stall detector).
pub(crate) fn diff_hashes(hashes: &[u64]) -> HashDiff {
    if hashes.is_empty() {
        return HashDiff {
            frames: 0,
            changed_pairs: 0,
            distinct_states: 0,
            max_frozen_run: 0,
        };
    }
    let mut changed_pairs = 0;
    let mut max_frozen_run = 0;
    let mut run = 0;
    for pair in hashes.windows(2) {
        if pair[0] == pair[1] {
            run += 1;
            max_frozen_run = max_frozen_run.max(run);
        } else {
            run = 0;
            changed_pairs += 1;
        }
    }
    HashDiff {
        frames: hashes.len(),
        changed_pairs,
        distinct_states: 1 + changed_pairs,
        max_frozen_run,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MotionSummary {
    pub settle_elapsed: f64,
    pub changed_pairs: usize,
    pub max_active_frozen_run: usize,
    pub max_step: f64,
}

/// Numeric motion oracle: `analyze()` must not report `no_settle` or Fail-level
/// `discontinuity`, settle must happen within `spec_duration` (no `duration`
/// Fail either), and pre-settle motion must not stall for repeated frames.
pub(crate) fn evaluate_motion(
    samples: &[Sample],
    target: f64,
    spec_duration: f64,
    profile_kind: ProfileKind,
) -> Result<MotionSummary, String> {
    if samples.len() < 3 {
        return Err(format!("too few samples: {}", samples.len()));
    }
    let profile = Profile::for_kind(profile_kind);
    let report = analyze(samples, target, spec_duration, &profile, &[])
        .map_err(|err| format!("analyze error: {err:?}"))?;
    if let Some(v) = report.violation_for("no_settle") {
        return Err(format!("no_settle at t={} value={}", v.t, v.value));
    }
    if let Some(v) = report.violation_for("discontinuity") {
        if v.severity == Severity::Fail {
            return Err(format!(
                "discontinuity Fail at t={} value={} threshold={}",
                v.t, v.value, v.threshold
            ));
        }
    }
    let t0 = samples[0].t;
    let settle = report
        .settle_t
        .ok_or_else(|| "settle_t is None".to_string())?;
    let settle_elapsed = settle - t0;
    if settle_elapsed > spec_duration + 1e-6 {
        return Err(format!(
            "settle {settle_elapsed:.4}s exceeds spec {spec_duration:.4}s"
        ));
    }
    if let Some(v) = report.violation_for("duration") {
        if v.severity == Severity::Fail {
            return Err(format!(
                "duration Fail at t={} value={} threshold={}",
                v.t, v.value, v.threshold
            ));
        }
    }
    let amplitude = (target - samples[0].x).abs().max(1e-6);
    let step_eps = amplitude * 1e-4;
    let mut changed_pairs = 0;
    let mut last_change = 0usize;
    for (i, pair) in samples.windows(2).enumerate() {
        if (pair[1].x - pair[0].x).abs() > step_eps {
            changed_pairs += 1;
            last_change = i + 1;
        }
    }
    // Frozen run strictly inside the active motion window (before the final
    // changing step): post-settle plateau must not count as a stall.
    let mut active_run = 0usize;
    let mut max_active = 0usize;
    for pair in samples[..last_change.max(1)].windows(2) {
        if (pair[1].x - pair[0].x).abs() <= step_eps {
            active_run += 1;
            max_active = max_active.max(active_run);
        } else {
            active_run = 0;
        }
    }
    Ok(MotionSummary {
        settle_elapsed,
        changed_pairs,
        max_active_frozen_run: max_active,
        max_step: report.max_step,
    })
}

/// Rendered-frame oracle: tessellates real egui output and verifies every mesh
/// vertex and clip rect is finite (catches NaN/Inf layout corruption). Returns
/// a deterministic hash over positions (quantized to 0.05pt) and vertex colors.
pub(crate) fn rendered_frame_hash(out: &FullOutput, ctx: &Context) -> Result<(u64, usize), String> {
    let mut hasher = DefaultHasher::new();
    out.shapes.len().hash(&mut hasher);
    for shape in &out.shapes {
        if !shape.clip_rect.is_finite() {
            return Err(format!("non-finite clip rect: {:?}", shape.clip_rect));
        }
    }
    let primitives = ctx.tessellate(out.shapes.clone(), out.pixels_per_point);
    let mut vertex_count = 0usize;
    for clipped in primitives {
        if !clipped.clip_rect.is_finite() {
            return Err("non-finite tessellated clip rect".into());
        }
        if let epaint::Primitive::Mesh(mesh) = clipped.primitive {
            mesh.vertices.len().hash(&mut hasher);
            for v in &mesh.vertices {
                vertex_count += 1;
                if !v.pos.is_finite() || !v.uv.is_finite() {
                    return Err(format!("non-finite vertex pos={:?}", v.pos));
                }
                ((v.pos.x * 20.0).round() as i64).hash(&mut hasher);
                ((v.pos.y * 20.0).round() as i64).hash(&mut hasher);
                v.color.to_array().hash(&mut hasher);
            }
        }
    }
    Ok((hasher.finish(), vertex_count))
}

/// General UI-overlap oracle: returns pairs of indices whose rect areas overlap
/// by more than 1pt in both axes (touching borders do not count).
pub(crate) fn overlap_pairs(rects: &[eframe::egui::Rect]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            let inter = rects[i].intersect(rects[j]);
            if inter.width() > 1.0 && inter.height() > 1.0 {
                out.push((i, j));
            }
        }
    }
    out
}

/// Persists failure evidence next to CI target dir so a failing run can be
/// reproduced from logs/artifacts without relying on local state.
pub(crate) fn save_failure_evidence(case: &str, seed: u64, payload: &serde_json::Value) -> PathBuf {
    let dir = PathBuf::from("target").join("qa").join("oracle-failures");
    let path = dir.join(format!("{case}-{seed}.json"));
    if std::fs::create_dir_all(&dir).is_ok() {
        let text = serde_json::to_string_pretty(payload).unwrap_or_default();
        let _ = std::fs::write(&path, text);
    }
    path
}

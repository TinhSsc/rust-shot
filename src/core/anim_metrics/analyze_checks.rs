use super::deviation::resample_f64;
use super::profiles::{Profile, ProfileKind};
use super::types::{
    finite_f64, median_sorted, median_unsorted, push_capped, AnalyzeError, Report, Sample,
    Severity, Step, Violation,
};
use super::TIME_EPS;

#[allow(clippy::too_many_arguments)]
pub(super) fn check_settle(
    r: &mut Report,
    samples: &[Sample],
    u: &[f64],
    duration: f64,
    max_dt: f64,
    profile: &Profile,
    t0: f64,
    t_last: f64,
    n: usize,
) {
    if profile.periodic {
        return;
    }
    let eps = profile.rel_eps as f64;
    let last_out = u.iter().rposition(|x| (x - 1.0).abs() > eps);
    r.settle_t = match last_out {
        Some(i) if i + 1 < n => Some(samples[i + 1].t as f64),
        Some(_) => None,
        None => Some(t0),
    };
    if !profile.requires_settle {
        return;
    }
    match r.settle_t {
        None => r.violations.push(Violation {
            t: t_last,
            metric: "no_settle",
            value: (u[n - 1] - 1.0).abs(),
            threshold: eps,
            severity: Severity::Fail,
            fix: "target chua dat hoac dao dong khong tat",
        }),
        Some(t) => {
            let elapsed = t - t0;
            let window = duration * profile.duration_tolerance as f64 + max_dt * 1.5 + TIME_EPS;
            let early_tol = (profile.duration_tolerance as f64).max(0.2);
            if elapsed > duration + window {
                r.violations.push(Violation {
                    t,
                    metric: "duration",
                    value: elapsed,
                    threshold: duration + window,
                    severity: Severity::Fail,
                    fix: "hoi tu tre hon thoi luong thiet ke",
                });
            } else if elapsed < duration * (1.0 - early_tol) - window {
                r.violations.push(Violation {
                    t,
                    metric: "duration",
                    value: elapsed,
                    threshold: (duration * (1.0 - early_tol) - window).max(0.0),
                    severity: Severity::Warn,
                    fix: "hoi tu som hon thoi luong thiet ke",
                });
            }
        }
    }
}

pub(super) fn check_discontinuities(
    r: &mut Report,
    steps: &[Step],
    profile: &Profile,
    allowed_jump_times: &[f64],
    eps: f64,
    duration: f64,
) -> Result<(), AnalyzeError> {
    let mut mags: Vec<f64> = steps.iter().map(|s| s.mag).filter(|m| *m > 1e-6).collect();
    mags.sort_by(|a, b| a.total_cmp(b));
    let median = median_sorted(&mags);
    let mean_nonzero = if mags.is_empty() {
        0.0
    } else {
        mags.iter().sum::<f64>() / mags.len() as f64
    };
    let robust_ref = if median > 1e-6 { median } else { mean_nonzero };
    for (k, step) in steps.iter().enumerate() {
        if k < profile.edge_frames || k + profile.edge_frames >= steps.len() {
            continue;
        }
        if allowed_jump_times
            .iter()
            .any(|at| (step.t_mid - *at).abs() <= 2.0 * step.dt.max(TIME_EPS))
        {
            continue;
        }
        if profile.allows_step {
            if step.mag > eps + 1e-6 {
                push_capped(
                    r,
                    Violation {
                        t: step.t_mid,
                        metric: "discontinuity",
                        value: step.mag,
                        threshold: eps,
                        severity: Severity::Fail,
                        fix: "Step chi duoc nhay tai allowed_jump_times",
                    },
                    5,
                );
            }
            continue;
        }
        let lo = k.saturating_sub(5);
        let hi = (k + 6).min(steps.len());
        let local: Vec<f64> = steps[lo..hi]
            .iter()
            .enumerate()
            .filter(|(off, _)| lo + off != k)
            .map(|(_, s)| s.mag)
            .filter(|m| *m > 1e-6)
            .collect();
        let local_ref = if local.is_empty() {
            robust_ref
        } else {
            median_unsorted(&local)
        };
        let outlier = local_ref > 1e-6
            && step.mag > profile.median_ratio as f64 * local_ref
            && step.mag > 0.01;
        let too_fast = step.v_norm.abs() > profile.max_velocity_factor as f64;
        if outlier || too_fast {
            let limit = if outlier && too_fast {
                (profile.median_ratio as f64 * local_ref)
                    .min(profile.max_velocity_factor as f64 * step.dt / duration)
            } else if outlier {
                profile.median_ratio as f64 * local_ref
            } else {
                profile.max_velocity_factor as f64 * step.dt / duration
            };
            let limit = finite_f64(limit, "threshold", step.index)?;
            push_capped(
                r,
                Violation {
                    t: step.t_mid,
                    metric: "discontinuity",
                    value: step.mag,
                    threshold: limit,
                    severity: Severity::Fail,
                    fix: "buoc nhay dot bien; kiem state bi reset hoac thieu noi suy",
                },
                5,
            );
        }
    }
    Ok(())
}

pub(super) fn check_seam(
    r: &mut Report,
    samples: &[Sample],
    duration: f64,
    profile: &Profile,
    t0: f64,
    t_last: f64,
    amplitude: f64,
    eps: f64,
) -> Result<(), AnalyzeError> {
    let t1 = t0 + duration;
    if t_last < t1 - TIME_EPS {
        r.violations.push(Violation {
            t: t_last,
            metric: "insufficient_coverage",
            value: t_last - t0,
            threshold: duration,
            severity: Severity::Fail,
            fix: "mau phai phu toi thieu mot chu ky de kiem seam",
        });
        return Ok(());
    }
    let (Some(a), Some(b)) = (resample_f64(samples, t0), resample_f64(samples, t1)) else {
        return Ok(());
    };
    let gap = finite_f64((b - a).abs() / amplitude, "seam_position_gap", 0)?;
    r.seam_position_gap = Some(gap);
    let h = (duration / 60.0).max(1e-4);
    let v_start = resample_f64(samples, t0 + h).and_then(|x1| {
        resample_f64(samples, t0 + 2.0 * h)
            .map(|x2| (-3.0 * a + 4.0 * x1 - x2) / (2.0 * h) / amplitude * duration)
    });
    let v_end = resample_f64(samples, t1 - h).and_then(|x0| {
        resample_f64(samples, t1 - 2.0 * h)
            .map(|xm| (3.0 * b - 4.0 * x0 + xm) / (2.0 * h) / amplitude * duration)
    });
    if let (Some(vs), Some(ve)) = (v_start, v_end) {
        let vs = finite_f64(vs, "seam_velocity_start", 0)?;
        let ve = finite_f64(ve, "seam_velocity_end", 0)?;
        r.seam_velocity_gap = Some((ve - vs).abs());
    }
    let severity = if profile.kind == ProfileKind::Loop {
        Severity::Fail
    } else {
        Severity::Warn
    };
    if gap > eps * 2.0 {
        r.violations.push(Violation {
            t: t1,
            metric: "loop_seam_position",
            value: gap,
            threshold: eps * 2.0,
            severity,
            fix: "diem noi chu ky bi lech; kiem pha/chu ky",
        });
    }
    if let Some(vgap) = r.seam_velocity_gap {
        if vgap > 0.1 {
            r.violations.push(Violation {
                t: t1,
                metric: "loop_seam_velocity",
                value: vgap,
                threshold: 0.1,
                severity: Severity::Warn,
                fix: "van toc lech tai diem noi chu ky",
            });
        }
    }
    Ok(())
}

pub(super) fn check_pulse(
    r: &mut Report,
    samples: &[Sample],
    u: &[f64],
    n: usize,
) -> Result<(), AnalyzeError> {
    let mut peaks_t: Vec<f64> = Vec::new();
    for k in 1..n.saturating_sub(1) {
        if u[k] > u[k - 1] && u[k] >= u[k + 1] {
            peaks_t.push(samples[k].t as f64);
        }
    }
    if peaks_t.len() < 3 {
        return Ok(());
    }
    let intervals: Vec<f64> = peaks_t.windows(2).map(|w| w[1] - w[0]).collect();
    let mean = intervals.iter().sum::<f64>() / intervals.len() as f64;
    let var = intervals.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / intervals.len() as f64;
    let cv = finite_f64(var.sqrt() / mean.max(1e-6), "period_stability", 0)?;
    if cv > 0.05 {
        r.violations.push(Violation {
            t: peaks_t[0],
            metric: "period_stability",
            value: cv,
            threshold: 0.05,
            severity: Severity::Warn,
            fix: "chu ky pulse khong deu; kiem thoi gian tich luy",
        });
    }
    Ok(())
}

pub(super) fn check_overshoot(r: &mut Report, u: &[f64], profile: &Profile, t0: f64) {
    let peak = u.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let valley = u.iter().cloned().fold(f64::INFINITY, f64::min);
    r.overshoot = (peak - 1.0).max(0.0);
    r.undershoot = (-valley).max(0.0);
    if profile.periodic {
        return;
    }
    if r.overshoot > profile.max_overshoot as f64 + 1e-4 {
        r.violations.push(Violation {
            t: t0,
            metric: "overshoot",
            value: r.overshoot,
            threshold: profile.max_overshoot as f64,
            severity: Severity::Fail,
            fix: "giam bien do / doi easing hoac khai bao profile cho phep overshoot",
        });
    }
    if r.undershoot > profile.max_undershoot as f64 + 1e-4 {
        r.violations.push(Violation {
            t: t0,
            metric: "undershoot",
            value: r.undershoot,
            threshold: profile.max_undershoot as f64,
            severity: Severity::Fail,
            fix: "khong duoc vuot qua diem xuat phat; kiem easing/profile",
        });
    }
}

pub(super) fn check_constant_speed(r: &mut Report, steps: &[Step], profile: &Profile, t0: f64) {
    if !profile.require_constant_speed || steps.len() < 3 {
        return;
    }
    let usable: Vec<f64> = steps
        .iter()
        .enumerate()
        .filter(|(k, _)| *k >= profile.edge_frames && *k + profile.edge_frames < steps.len())
        .map(|(_, s)| s.v_norm)
        .collect();
    if usable.len() < 2 {
        return;
    }
    let mean = usable.iter().sum::<f64>() / usable.len() as f64;
    if mean.abs() <= 1e-9 {
        return;
    }
    let max_dev = usable
        .iter()
        .map(|v| (v - mean).abs() / mean.abs())
        .fold(0.0_f64, f64::max);
    if max_dev > profile.speed_tolerance as f64 + 1e-6 {
        r.violations.push(Violation {
            t: t0,
            metric: "constant_speed",
            value: max_dev,
            threshold: profile.speed_tolerance as f64,
            severity: Severity::Fail,
            fix: "Linear phai co van toc khong doi; neu cong thi doi profile/easing",
        });
    }
}

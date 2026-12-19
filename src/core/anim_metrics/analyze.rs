use super::analyze_checks::{
    check_constant_speed, check_discontinuities, check_overshoot, check_pulse, check_seam,
    check_settle,
};
use super::profiles::{Profile, ProfileKind};
use super::types::{
    finite_f64, validate_profile, AnalyzeError, Report, Sample, Severity, Step, Violation,
};
use super::{AMPLITUDE_EPS, TIME_EPS, VALUE_EPS};

pub fn analyze(
    samples: &[Sample],
    target: f64,
    nominal_duration_s: f64,
    profile: &Profile,
    allowed_jump_times: &[f64],
) -> Result<Report, AnalyzeError> {
    validate_inputs(
        samples,
        target,
        nominal_duration_s,
        profile,
        allowed_jump_times,
    )?;
    let t0 = samples[0].t as f64;
    let t_last = samples[samples.len() - 1].t as f64;
    let duration = nominal_duration_s;
    let start = samples[0].x as f64;
    let signed_span = target - start;
    let amplitude = signed_span.abs();
    let mut r = Report {
        kind: profile.kind,
        frames: samples.len(),
        duration_s: finite_f64(t_last - t0, "duration_s", 0)?,
        max_step: 0.0,
        max_speed: 0.0,
        max_accel: 0.0,
        max_jerk: 0.0,
        reversals: 0,
        overshoot: 0.0,
        undershoot: 0.0,
        settle_t: None,
        clamp_violation: None,
        seam_position_gap: None,
        seam_velocity_gap: None,
        curve_max_error: None,
        curve_rmse: None,
        skip_reason: None,
        violations: Vec::new(),
    };
    if amplitude < AMPLITUDE_EPS {
        check_zero_amplitude(&mut r, samples, start, t0);
        return Ok(r);
    }
    let u: Vec<f64> = samples
        .iter()
        .map(|s| (s.x as f64 - start) / signed_span)
        .collect();
    let n = samples.len();
    check_clamp(&mut r, samples, profile);
    let (steps, max_dt) = build_steps(&mut r, samples, &u, duration, t0)?;
    compute_accel_jerk(&mut r, &steps, duration)?;
    check_reversals(&mut r, &steps, samples, profile, t0);
    check_decay(&mut r, samples, &u, profile);
    check_overshoot(&mut r, &u, profile, t0);
    check_constant_speed(&mut r, &steps, profile, t0);
    check_settle(
        &mut r, samples, &u, duration, max_dt, profile, t0, t_last, n,
    );
    let eps = profile.rel_eps as f64;
    check_discontinuities(&mut r, &steps, profile, allowed_jump_times, eps, duration)?;
    if profile.periodic {
        check_seam(
            &mut r, samples, duration, profile, t0, t_last, amplitude, eps,
        )?;
        if profile.kind == ProfileKind::Pulse {
            check_pulse(&mut r, samples, &u, n)?;
        }
    }
    Ok(r)
}

fn validate_inputs(
    samples: &[Sample],
    target: f64,
    nominal_duration_s: f64,
    profile: &Profile,
    allowed_jump_times: &[f64],
) -> Result<(), AnalyzeError> {
    if !target.is_finite() {
        return Err(AnalyzeError::NonFinite {
            index: 0,
            field: "target",
        });
    }
    if !nominal_duration_s.is_finite() || nominal_duration_s <= 0.0 {
        return Err(AnalyzeError::NonPositiveDuration {
            duration: nominal_duration_s,
        });
    }
    validate_profile(profile)?;
    for at in allowed_jump_times {
        if !at.is_finite() {
            return Err(AnalyzeError::NonFinite {
                index: 0,
                field: "allowed_jump_times",
            });
        }
    }
    if samples.len() < 3 {
        return Err(AnalyzeError::TooFewSamples {
            count: samples.len(),
        });
    }
    for (i, s) in samples.iter().enumerate() {
        if !s.t.is_finite() {
            return Err(AnalyzeError::NonFinite {
                index: i,
                field: "t",
            });
        }
        if !s.x.is_finite() {
            return Err(AnalyzeError::NonFinite {
                index: i,
                field: "x",
            });
        }
    }
    for i in 1..samples.len() {
        let prev = samples[i - 1].t;
        let cur = samples[i].t;
        if cur < prev - TIME_EPS {
            return Err(AnalyzeError::NonMonotonicTime {
                index: i,
                previous: samples[i - 1].t,
                current: samples[i].t,
            });
        }
        if (cur - prev).abs() <= TIME_EPS
            && (samples[i].x - samples[i - 1].x).abs() as f64 > VALUE_EPS
        {
            return Err(AnalyzeError::DuplicateTimestampConflict {
                index: i,
                t: samples[i].t,
            });
        }
    }
    Ok(())
}

fn check_zero_amplitude(r: &mut Report, samples: &[Sample], start: f64, t0: f64) {
    let drift = samples
        .iter()
        .map(|s| (s.x as f64 - start).abs())
        .fold(0.0_f64, f64::max);
    if drift > 1e-3 {
        r.violations.push(Violation {
            t: t0,
            metric: "motion_without_amplitude",
            value: drift,
            threshold: 1e-3,
            severity: Severity::Fail,
            fix: "target trung start nhung gia tri van doi",
        });
    } else {
        r.skip_reason = Some("zero_amplitude");
    }
}

fn check_clamp(r: &mut Report, samples: &[Sample], profile: &Profile) {
    let Some((lo, hi)) = profile.clamp else {
        return;
    };
    if let Some(s) = samples
        .iter()
        .find(|s| (s.x as f64) < lo as f64 - 1e-4 || (s.x as f64) > hi as f64 + 1e-4)
    {
        r.clamp_violation = Some(s.x as f64);
        r.violations.push(Violation {
            t: s.t as f64,
            metric: "clamp",
            value: s.x as f64,
            threshold: if (s.x as f64) < lo as f64 {
                lo as f64
            } else {
                hi as f64
            },
            severity: Severity::Fail,
            fix: "kep gia tri vao khoang hop le (vd opacity 0..1)",
        });
    }
}

fn build_steps(
    r: &mut Report,
    samples: &[Sample],
    u: &[f64],
    duration: f64,
    t0: f64,
) -> Result<(Vec<Step>, f64), AnalyzeError> {
    let mut steps = Vec::new();
    let mut zero_dt_pairs = 0usize;
    let mut max_dt = 0.0_f64;
    for i in 1..samples.len() {
        let dt = samples[i].t as f64 - samples[i - 1].t as f64;
        if dt.abs() <= TIME_EPS {
            zero_dt_pairs += 1;
            continue;
        }
        let du = u[i] - u[i - 1];
        let t_mid = (samples[i].t as f64 + samples[i - 1].t as f64) * 0.5;
        let v_norm = finite_f64(du / dt * duration, "v_norm", i)?;
        let mag = finite_f64(du.abs(), "step", i)?;
        max_dt = max_dt.max(dt);
        steps.push(Step {
            index: i,
            t_mid,
            dt,
            mag,
            v_norm,
        });
    }
    if zero_dt_pairs > 0 {
        r.violations.push(Violation {
            t: t0,
            metric: "zero_dt",
            value: zero_dt_pairs as f64,
            threshold: 0.0,
            severity: Severity::Warn,
            fix: "dt = 0 phai giu nguyen state, khong chia 0",
        });
    }
    r.max_step = steps.iter().map(|s| s.mag).fold(0.0_f64, f64::max);
    r.max_speed = steps.iter().map(|s| s.v_norm.abs()).fold(0.0_f64, f64::max);
    Ok((steps, max_dt))
}

fn compute_accel_jerk(r: &mut Report, steps: &[Step], duration: f64) -> Result<(), AnalyzeError> {
    let mut accels: Vec<(f64, f64)> = Vec::new();
    for w in steps.windows(2) {
        let dt_mid = w[1].t_mid - w[0].t_mid;
        if dt_mid > TIME_EPS {
            let a = finite_f64(
                (w[1].v_norm - w[0].v_norm) / dt_mid * duration,
                "accel",
                w[1].index,
            )?;
            accels.push(((w[0].t_mid + w[1].t_mid) * 0.5, a));
        }
    }
    r.max_accel = accels.iter().map(|(_, a)| a.abs()).fold(0.0_f64, f64::max);
    for w in accels.windows(2) {
        let dt = w[1].0 - w[0].0;
        if dt > TIME_EPS {
            let j = finite_f64((w[1].1 - w[0].1) / dt * duration, "jerk", 0)?;
            r.max_jerk = r.max_jerk.max(j.abs());
        }
    }
    Ok(())
}

fn check_reversals(r: &mut Report, steps: &[Step], samples: &[Sample], profile: &Profile, t0: f64) {
    let v_eps = 0.01;
    let mut prev_sign = 0i8;
    let mut rev_times: Vec<f64> = Vec::new();
    for (k, step) in steps.iter().enumerate() {
        if k < profile.edge_frames || k + profile.edge_frames >= steps.len() {
            continue;
        }
        let sign = if step.v_norm > v_eps {
            1
        } else if step.v_norm < -v_eps {
            -1
        } else {
            0
        };
        if sign != 0 {
            if prev_sign != 0 && sign != prev_sign {
                r.reversals += 1;
                rev_times.push(samples[step.index].t as f64);
            }
            prev_sign = sign;
        }
    }
    if !profile.allow_reversal && r.reversals > 0 {
        r.violations.push(Violation {
            t: rev_times.first().copied().unwrap_or(t0),
            metric: "reversal",
            value: r.reversals as f64,
            threshold: 0.0,
            severity: Severity::Fail,
            fix: "animation nay phai don dieu; neu co y bounce doi profile",
        });
    }
}

fn check_decay(r: &mut Report, samples: &[Sample], u: &[f64], profile: &Profile) {
    if !profile.require_decay {
        return;
    }
    let n = samples.len();
    let mut peaks: Vec<(f64, f64)> = Vec::new();
    let mut troughs: Vec<(f64, f64)> = Vec::new();
    for k in 1..n.saturating_sub(1) {
        if u[k] > u[k - 1] && u[k] >= u[k + 1] && u[k] > 1.0 {
            peaks.push((samples[k].t as f64, u[k] - 1.0));
        }
        if u[k] < u[k - 1] && u[k] <= u[k + 1] && u[k] < 0.0 {
            troughs.push((samples[k].t as f64, -u[k]));
        }
    }
    for seq in [peaks, troughs] {
        for w in seq.windows(2) {
            if w[1].1 > w[0].1 * 1.1 + 1e-4 {
                r.violations.push(Violation {
                    t: w[1].0,
                    metric: "undamped",
                    value: w[1].1,
                    threshold: w[0].1 * 1.1,
                    severity: Severity::Warn,
                    fix: "spring phai tat dan; kiem damping",
                });
                break;
            }
        }
    }
}

pub fn analyze_with_curve(
    samples: &[Sample],
    target: f64,
    nominal_duration_s: f64,
    profile: &Profile,
    allowed_jump_times: &[f64],
    curve: &dyn Fn(f64) -> f64,
) -> Result<Report, AnalyzeError> {
    let mut r = analyze(
        samples,
        target,
        nominal_duration_s,
        profile,
        allowed_jump_times,
    )?;
    if r.skip_reason.is_some() {
        return Ok(r);
    }
    let start = samples[0].x as f64;
    let signed_span = target as f64 - start;
    if signed_span.abs() < AMPLITUDE_EPS {
        return Ok(r);
    }
    let t0 = samples[0].t as f64;
    let duration = nominal_duration_s;
    let mut max_err = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    let mut count = 0usize;
    for (i, s) in samples.iter().enumerate() {
        let p = ((s.t - t0) / duration).clamp(0.0, 1.0);
        let expected = curve(p);
        if !expected.is_finite() {
            return Err(AnalyzeError::NonFinite {
                index: i,
                field: "curve",
            });
        }
        let u = (s.x - start) / signed_span;
        let err = (u - expected).abs();
        max_err = max_err.max(err);
        sum_sq += err * err;
        count += 1;
    }
    let rmse = (sum_sq / count.max(1) as f64).sqrt();
    r.curve_max_error = Some(max_err);
    r.curve_rmse = Some(rmse);
    if max_err > profile.curve_tolerance as f64 + 1e-6 {
        r.violations.push(Violation {
            t: t0,
            metric: "curve",
            value: max_err,
            threshold: profile.curve_tolerance as f64,
            severity: Severity::Fail,
            fix: "kiem tra ham easing so voi duong cong khai bao",
        });
    }
    Ok(r)
}

use super::types::{DeviationError, Sample};
use super::{AMPLITUDE_EPS, TIME_EPS, VALUE_EPS};

pub fn resample_f64(samples: &[Sample], t: f64) -> Option<f64> {
    if samples.len() < 2 {
        return None;
    }
    let first = samples[0].t as f64;
    let last = samples[samples.len() - 1].t as f64;
    if t < first - TIME_EPS || t > last + TIME_EPS {
        return None;
    }
    let t = t.clamp(first, last);
    let i = samples.partition_point(|s| (s.t as f64) < t);
    if i == 0 {
        return Some(samples[0].x as f64);
    }
    if i >= samples.len() {
        return Some(samples[samples.len() - 1].x as f64);
    }
    let (a, b) = (samples[i - 1], samples[i]);
    let span = b.t as f64 - a.t as f64;
    if span <= TIME_EPS {
        return Some(b.x as f64);
    }
    let k = (t - a.t as f64) / span;
    Some(a.x as f64 + (b.x as f64 - a.x as f64) * k)
}

pub fn resample(samples: &[Sample], t: f64) -> Option<f64> {
    resample_f64(samples, t)
}

fn validate_deviation_input(samples: &[Sample], which: &'static str) -> Result<(), DeviationError> {
    if samples.len() < 2 {
        return Err(DeviationError::TooFewSamples {
            which,
            count: samples.len(),
        });
    }
    for (i, s) in samples.iter().enumerate() {
        if !s.t.is_finite() {
            return Err(DeviationError::NonFinite {
                which,
                index: i,
                field: "t",
            });
        }
        if !s.x.is_finite() {
            return Err(DeviationError::NonFinite {
                which,
                index: i,
                field: "x",
            });
        }
    }
    for i in 1..samples.len() {
        let prev = samples[i - 1].t;
        let cur = samples[i].t;
        if cur < prev - TIME_EPS {
            return Err(DeviationError::NonMonotonicTime { which, index: i });
        }
        if (cur - prev).abs() <= TIME_EPS
            && (samples[i].x - samples[i - 1].x).abs() as f64 > VALUE_EPS
        {
            return Err(DeviationError::DuplicateTimestampConflict { which, index: i });
        }
    }
    Ok(())
}

pub fn max_deviation(a: &[Sample], b: &[Sample]) -> Result<f64, DeviationError> {
    validate_deviation_input(a, "a")?;
    validate_deviation_input(b, "b")?;
    let t0 = (a[0].t.max(b[0].t)) as f64;
    let t1 = (a[a.len() - 1].t.min(b[b.len() - 1].t)) as f64;
    if t1 <= t0 + TIME_EPS {
        return Err(DeviationError::NoOverlap);
    }
    let mut times: Vec<f64> = a
        .iter()
        .chain(b.iter())
        .map(|s| s.t as f64)
        .filter(|t| *t >= t0 - TIME_EPS && *t <= t1 + TIME_EPS)
        .collect();
    times.sort_by(|x, y| x.total_cmp(y));
    times.dedup_by(|x, y| (*x - *y).abs() <= TIME_EPS);
    let mut worst = 0.0_f64;
    for (idx, t) in times.iter().enumerate() {
        let xa = resample_f64(a, *t).ok_or(DeviationError::NoOverlap)?;
        let xb = resample_f64(b, *t).ok_or(DeviationError::NoOverlap)?;
        let d = (xa - xb).abs();
        if !d.is_finite() {
            return Err(DeviationError::NumericOverflow {
                metric: "deviation",
                index: idx,
            });
        }
        worst = worst.max(d);
    }
    Ok(worst)
}

pub fn max_normalized_deviation(
    a: &[Sample],
    b: &[Sample],
    amplitude: f64,
) -> Result<f64, DeviationError> {
    if !amplitude.is_finite() {
        return Err(DeviationError::NonFinite {
            which: "amplitude",
            index: 0,
            field: "amplitude",
        });
    }
    if amplitude.abs() < AMPLITUDE_EPS {
        return Err(DeviationError::ZeroAmplitude);
    }
    let raw = max_deviation(a, b)?;
    let normalized = raw / amplitude.abs();
    if normalized.is_finite() {
        Ok(normalized)
    } else {
        Err(DeviationError::NumericOverflow {
            metric: "normalized_deviation",
            index: 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeProfile {
    Hz30,
    Hz60,
    Hz90,
    Hz120,
    Hz144,
    Hz240,
    Variable,
    DroppedFrame,
    Spike50,
    Spike100,
    Pause500,
    Pause1000,
    ZeroDt,
}

fn lcg01(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32) / 16_777_216.0
}

pub fn dt_sequence(profile: TimeProfile, base_dt: f32, frames: usize) -> Vec<f32> {
    let mut v = vec![base_dt; frames];
    let mut seed = 0x1234_5678u32;
    match profile {
        TimeProfile::Hz30 => v = vec![1.0 / 30.0; frames],
        TimeProfile::Hz60 => v = vec![1.0 / 60.0; frames],
        TimeProfile::Hz90 => v = vec![1.0 / 90.0; frames],
        TimeProfile::Hz120 => v = vec![1.0 / 120.0; frames],
        TimeProfile::Hz144 => v = vec![1.0 / 144.0; frames],
        TimeProfile::Hz240 => v = vec![1.0 / 240.0; frames],
        TimeProfile::Variable => {
            for d in v.iter_mut() {
                *d = 1.0 / 240.0 + lcg01(&mut seed) * (1.0 / 30.0 - 1.0 / 240.0);
            }
        }
        TimeProfile::DroppedFrame => {
            if frames > 10 {
                v[10] = base_dt * 2.0;
            }
        }
        TimeProfile::Spike50 => {
            if frames > 10 {
                v[10] = 0.050;
            }
        }
        TimeProfile::Spike100 => {
            if frames > 10 {
                v[10] = 0.100;
            }
        }
        TimeProfile::Pause500 => {
            if frames > 10 {
                v[10] = 0.500;
            }
        }
        TimeProfile::Pause1000 => {
            if frames > 10 {
                v[10] = 1.000;
            }
        }
        TimeProfile::ZeroDt => {
            if frames > 10 {
                v[10] = 0.0;
            }
        }
    }
    v
}

pub fn sample_with_dt(mut step: impl FnMut(f32) -> f32, dts: &[f32]) -> Vec<Sample> {
    let mut t = 0.0_f32;
    let mut out = Vec::with_capacity(dts.len() + 1);
    out.push(Sample::new(t as f64, step(0.0) as f64));
    for dt in dts {
        let dt = dt.max(0.0);
        t += dt;
        out.push(Sample::new(t as f64, step(dt) as f64));
    }
    out
}

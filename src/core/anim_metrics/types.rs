use super::profiles::{Profile, ProfileKind};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub t: f64,
    pub x: f64,
}

impl Sample {
    pub fn new(t: f64, x: f64) -> Self {
        Self { t, x }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Violation {
    pub t: f64,
    pub metric: &'static str,
    pub value: f64,
    pub threshold: f64,
    pub severity: Severity,
    pub fix: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Warn,
    Fail,
    Skip,
}

impl Verdict {
    pub fn rank(self) -> u8 {
        match self {
            Verdict::Pass => 0,
            Verdict::Skip => 1,
            Verdict::Warn => 2,
            Verdict::Fail => 3,
        }
    }
    pub fn worst(self, other: Verdict) -> Verdict {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Warn => "WARN",
            Verdict::Fail => "FAIL",
            Verdict::Skip => "SKIP",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalyzeError {
    TooFewSamples {
        count: usize,
    },
    NonFinite {
        index: usize,
        field: &'static str,
    },
    NonPositiveDuration {
        duration: f64,
    },
    NonMonotonicTime {
        index: usize,
        previous: f64,
        current: f64,
    },
    DuplicateTimestampConflict {
        index: usize,
        t: f64,
    },
    NumericOverflow {
        metric: &'static str,
        index: usize,
    },
    InvalidProfile {
        reason: &'static str,
    },
}

impl fmt::Display for AnalyzeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewSamples { count } => write!(f, "too_few_samples:{count}"),
            Self::NonFinite { index, field } => write!(f, "non_finite:{field}@{index}"),
            Self::NonPositiveDuration { duration } => write!(f, "non_positive_duration:{duration}"),
            Self::NonMonotonicTime {
                index,
                previous,
                current,
            } => {
                write!(f, "non_monotonic_time:{index}:{previous}->{current}")
            }
            Self::DuplicateTimestampConflict { index, t } => {
                write!(f, "duplicate_timestamp_conflict:{index}@{t}")
            }
            Self::NumericOverflow { metric, index } => {
                write!(f, "numeric_overflow:{metric}@{index}")
            }
            Self::InvalidProfile { reason } => write!(f, "invalid_profile:{reason}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeviationError {
    TooFewSamples {
        which: &'static str,
        count: usize,
    },
    NonFinite {
        which: &'static str,
        index: usize,
        field: &'static str,
    },
    NonMonotonicTime {
        which: &'static str,
        index: usize,
    },
    DuplicateTimestampConflict {
        which: &'static str,
        index: usize,
    },
    NoOverlap,
    ZeroAmplitude,
    NumericOverflow {
        metric: &'static str,
        index: usize,
    },
}

impl fmt::Display for DeviationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewSamples { which, count } => write!(f, "too_few_samples:{which}:{count}"),
            Self::NonFinite {
                which,
                index,
                field,
            } => write!(f, "non_finite:{which}:{field}@{index}"),
            Self::NonMonotonicTime { which, index } => {
                write!(f, "non_monotonic_time:{which}@{index}")
            }
            Self::DuplicateTimestampConflict { which, index } => {
                write!(f, "duplicate_timestamp_conflict:{which}@{index}")
            }
            Self::NoOverlap => write!(f, "no_overlap"),
            Self::ZeroAmplitude => write!(f, "zero_amplitude"),
            Self::NumericOverflow { metric, index } => {
                write!(f, "numeric_overflow:{metric}@{index}")
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Report {
    pub kind: ProfileKind,
    pub frames: usize,
    pub duration_s: f64,
    pub max_step: f64,
    pub max_speed: f64,
    pub max_accel: f64,
    pub max_jerk: f64,
    pub reversals: usize,
    pub overshoot: f64,
    pub undershoot: f64,
    pub settle_t: Option<f64>,
    pub clamp_violation: Option<f64>,
    pub seam_position_gap: Option<f64>,
    pub seam_velocity_gap: Option<f64>,
    pub curve_max_error: Option<f64>,
    pub curve_rmse: Option<f64>,
    pub skip_reason: Option<&'static str>,
    pub violations: Vec<Violation>,
}

impl Report {
    pub fn verdict(&self) -> Verdict {
        if self.violations.iter().any(|v| v.severity == Severity::Fail) {
            Verdict::Fail
        } else if self.violations.iter().any(|v| v.severity == Severity::Warn) {
            Verdict::Warn
        } else if self.skip_reason.is_some() {
            Verdict::Skip
        } else {
            Verdict::Pass
        }
    }
    pub fn worst_metric(&self) -> Option<&Violation> {
        self.violations.iter().max_by(|a, b| {
            a.severity
                .cmp(&b.severity)
                .then(a.value.total_cmp(&b.value))
        })
    }
    pub fn violation_for(&self, metric: &str) -> Option<&Violation> {
        self.violations
            .iter()
            .filter(|v| v.metric == metric)
            .max_by(|a, b| {
                a.severity
                    .cmp(&b.severity)
                    .then(a.value.total_cmp(&b.value))
            })
    }
    pub fn has_metric(&self, metric: &str) -> bool {
        self.violations.iter().any(|v| v.metric == metric)
    }
    pub fn is_finite(&self) -> bool {
        let values = [
            self.duration_s,
            self.max_step,
            self.max_speed,
            self.max_accel,
            self.max_jerk,
            self.overshoot,
            self.undershoot,
        ];
        values.iter().all(|v| v.is_finite())
            && self
                .violations
                .iter()
                .all(|v| v.t.is_finite() && v.value.is_finite() && v.threshold.is_finite())
    }
}

pub(super) fn push_capped(r: &mut Report, v: Violation, cap: usize) {
    if r.violations.iter().filter(|x| x.metric == v.metric).count() < cap {
        r.violations.push(v);
    }
}

pub(super) fn validate_profile(p: &Profile) -> Result<(), AnalyzeError> {
    let finite_nonneg = |v: f32| v.is_finite() && v >= 0.0;
    if !(p.rel_eps.is_finite() && p.rel_eps > 0.0) {
        return Err(AnalyzeError::InvalidProfile { reason: "rel_eps" });
    }
    if !(p.median_ratio.is_finite() && p.median_ratio > 0.0) {
        return Err(AnalyzeError::InvalidProfile {
            reason: "median_ratio",
        });
    }
    if !finite_nonneg(p.duration_tolerance) {
        return Err(AnalyzeError::InvalidProfile {
            reason: "duration_tolerance",
        });
    }
    if !finite_nonneg(p.curve_tolerance) {
        return Err(AnalyzeError::InvalidProfile {
            reason: "curve_tolerance",
        });
    }
    if !finite_nonneg(p.speed_tolerance) {
        return Err(AnalyzeError::InvalidProfile {
            reason: "speed_tolerance",
        });
    }
    if !(p.max_velocity_factor > 0.0) || p.max_velocity_factor.is_nan() {
        return Err(AnalyzeError::InvalidProfile {
            reason: "max_velocity_factor",
        });
    }
    if !finite_nonneg(p.max_overshoot) || !finite_nonneg(p.max_undershoot) {
        return Err(AnalyzeError::InvalidProfile {
            reason: "overshoot",
        });
    }
    if let Some((lo, hi)) = p.clamp {
        if !lo.is_finite() || !hi.is_finite() || lo >= hi {
            return Err(AnalyzeError::InvalidProfile { reason: "clamp" });
        }
    }
    Ok(())
}

pub(super) fn finite_f64(v: f64, metric: &'static str, index: usize) -> Result<f64, AnalyzeError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(AnalyzeError::NumericOverflow { metric, index })
    }
}

pub(super) fn median_sorted(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values[values.len() / 2]
    }
}

pub(super) fn median_unsorted(values: &[f64]) -> f64 {
    let mut copy = values.to_vec();
    copy.sort_by(|a, b| a.total_cmp(b));
    median_sorted(&copy)
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Step {
    pub(super) index: usize,
    pub(super) t_mid: f64,
    pub(super) dt: f64,
    pub(super) mag: f64,
    pub(super) v_norm: f64,
}

#![allow(dead_code)]
#![allow(clippy::all)]
use std::fmt;
use std::path::PathBuf;

pub const SCHEMA_VERSION: &str = "1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordVerdict {
    Pass,
    Warn,
    Fail,
    Skip,
}

impl RecordVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
            Self::Skip => "SKIP",
        }
    }
    pub fn rank(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Skip => 1,
            Self::Warn => 2,
            Self::Fail => 3,
        }
    }
    pub fn worst(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "PASS" => Some(Self::Pass),
            "WARN" => Some(Self::Warn),
            "FAIL" => Some(Self::Fail),
            "SKIP" => Some(Self::Skip),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    A,
    B,
    C,
}

impl Layer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            _ => None,
        }
    }
    pub fn file_name(self) -> &'static str {
        match self {
            Self::A => "layer-a.jsonl",
            Self::B => "layer-b.jsonl",
            Self::C => "layer-c.jsonl",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunKind {
    Normal,
    Baseline,
    Candidate,
    Release,
}

impl RunKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Baseline => "baseline",
            Self::Candidate => "candidate",
            Self::Release => "release",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "normal" => Some(Self::Normal),
            "baseline" => Some(Self::Baseline),
            "candidate" => Some(Self::Candidate),
            "release" => Some(Self::Release),
            _ => None,
        }
    }
    pub fn protected(self) -> bool {
        matches!(self, Self::Baseline | Self::Release)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    None,
    Animation,
    Tool,
    Environment,
    MissingData,
}

impl ErrorClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Animation => "animation",
            Self::Tool => "tool",
            Self::Environment => "environment",
            Self::MissingData => "missing_data",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchScope {
    None,
    Synthetic,
    Component,
    FullApp,
}

impl BenchScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Synthetic => "synthetic",
            Self::Component => "component",
            Self::FullApp => "full_app",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReportError {
    EmptyField { field: &'static str },
    NonFiniteNumber { field: &'static str },
    SkipWithoutCause,
    SkipWithoutErrorClass,
    FailWithoutDiagnosis,
    LayerCWithoutScope,
    LayerCWithoutSource,
    InvalidBenchmarkAttribution { check: String, source: &'static str },
    Io { path: PathBuf, message: String },
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField { field } => write!(f, "empty_field:{field}"),
            Self::NonFiniteNumber { field } => write!(f, "non_finite_number:{field}"),
            Self::SkipWithoutCause => write!(f, "skip_without_cause"),
            Self::SkipWithoutErrorClass => write!(f, "skip_without_error_class"),
            Self::FailWithoutDiagnosis => write!(f, "fail_without_diagnosis"),
            Self::LayerCWithoutScope => write!(f, "layer_c_without_scope"),
            Self::LayerCWithoutSource => write!(f, "layer_c_without_source"),
            Self::InvalidBenchmarkAttribution { check, source } => {
                write!(f, "invalid_benchmark_attribution:{check}:{source}")
            }
            Self::Io { path, message } => write!(f, "io:{}:{message}", path.display()),
        }
    }
}

mod record;
pub use record::{emit, Record};

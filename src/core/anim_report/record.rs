use super::{BenchScope, ErrorClass, Layer, RecordVerdict, ReportError, RunKind, SCHEMA_VERSION};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Record<'a> {
    pub animation: &'a str,
    pub layer: Layer,
    pub check: &'a str,
    pub verdict: RecordVerdict,
    pub value: Option<f64>,
    pub threshold: Option<f64>,
    pub unit: &'a str,
    pub t: Option<f64>,
    pub cause: &'a str,
    pub fix: &'a str,
    pub category: &'a str,
    pub error_class: ErrorClass,
    pub env: &'a str,
    pub source: &'a str,
    pub bench_scope: BenchScope,
    pub required: bool,
}

impl<'a> Record<'a> {
    pub fn new(animation: &'a str, layer: Layer, check: &'a str, verdict: RecordVerdict) -> Self {
        Self {
            animation,
            layer,
            check,
            verdict,
            value: None,
            threshold: None,
            unit: "",
            t: None,
            cause: "",
            fix: "",
            category: match layer {
                Layer::A => "logic",
                Layer::B => "visual",
                Layer::C => "performance",
            },
            error_class: if verdict == RecordVerdict::Fail {
                ErrorClass::Animation
            } else {
                ErrorClass::None
            },
            env: "windows",
            source: "core_analyze",
            bench_scope: BenchScope::None,
            required: true,
        }
    }
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }
    pub fn threshold(mut self, threshold: f64) -> Self {
        self.threshold = Some(threshold);
        self
    }
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }
    pub fn at(mut self, t: f64) -> Self {
        self.t = Some(t);
        self
    }
    pub fn cause(mut self, cause: &'a str) -> Self {
        self.cause = cause;
        self
    }
    pub fn fix(mut self, fix: &'a str) -> Self {
        self.fix = fix;
        self
    }
    pub fn category(mut self, category: &'a str) -> Self {
        self.category = category;
        self
    }
    pub fn error_class(mut self, error_class: ErrorClass) -> Self {
        self.error_class = error_class;
        self
    }
    pub fn env(mut self, env: &'a str) -> Self {
        self.env = env;
        self
    }
    pub fn source(mut self, source: &'a str) -> Self {
        self.source = source;
        self
    }
    pub fn bench_scope(mut self, bench_scope: BenchScope) -> Self {
        self.bench_scope = bench_scope;
        self
    }
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    pub fn validate(&self) -> Result<(), ReportError> {
        if self.animation.trim().is_empty() {
            return Err(ReportError::EmptyField { field: "animation" });
        }
        if self.check.trim().is_empty() {
            return Err(ReportError::EmptyField { field: "check" });
        }
        if self.category.trim().is_empty() {
            return Err(ReportError::EmptyField { field: "category" });
        }
        if self.env.trim().is_empty() {
            return Err(ReportError::EmptyField { field: "env" });
        }
        for (name, value) in [
            ("value", self.value),
            ("threshold", self.threshold),
            ("t", self.t),
        ] {
            if let Some(v) = value {
                if !v.is_finite() {
                    return Err(ReportError::NonFiniteNumber { field: name });
                }
            }
        }
        if self.verdict == RecordVerdict::Skip {
            if self.cause.trim().is_empty() {
                return Err(ReportError::SkipWithoutCause);
            }
            if self.error_class == ErrorClass::None {
                return Err(ReportError::SkipWithoutErrorClass);
            }
        }
        if self.verdict == RecordVerdict::Fail
            && self.cause.trim().is_empty()
            && self.fix.trim().is_empty()
        {
            return Err(ReportError::FailWithoutDiagnosis);
        }
        if self.layer == Layer::C {
            if self.bench_scope == BenchScope::None {
                return Err(ReportError::LayerCWithoutScope);
            }
            if self.source.trim().is_empty() {
                return Err(ReportError::LayerCWithoutSource);
            }
            if matches!(self.check, "frame_pacing" | "missed_present")
                && self.source == "closure_time"
            {
                return Err(ReportError::InvalidBenchmarkAttribution {
                    check: self.check.to_string(),
                    source: "closure_time",
                });
            }
        }
        Ok(())
    }
    pub fn to_jsonl(&self, run_id: &str, run_kind: RunKind) -> Result<String, ReportError> {
        self.validate()?;
        if run_id.trim().is_empty() {
            return Err(ReportError::EmptyField { field: "run_id" });
        }
        let mut out = String::new();
        out.push('{');
        field_str(&mut out, "schema_version", SCHEMA_VERSION, false);
        field_str(&mut out, "run_id", run_id, true);
        field_str(&mut out, "run_kind", run_kind.as_str(), true);
        field_str(&mut out, "animation", self.animation, true);
        field_str(&mut out, "layer", self.layer.as_str(), true);
        field_str(&mut out, "check", self.check, true);
        field_str(&mut out, "verdict", self.verdict.as_str(), true);
        field_opt_num(&mut out, "value", self.value)?;
        field_opt_num(&mut out, "threshold", self.threshold)?;
        field_str(&mut out, "unit", self.unit, true);
        field_opt_num(&mut out, "t", self.t)?;
        field_str(&mut out, "cause", self.cause, true);
        field_str(&mut out, "fix", self.fix, true);
        field_str(&mut out, "category", self.category, true);
        field_str(&mut out, "error_class", self.error_class.as_str(), true);
        field_str(&mut out, "env", self.env, true);
        field_str(&mut out, "source", self.source, true);
        field_str(&mut out, "bench_scope", self.bench_scope.as_str(), true);
        out.push_str(",\"required\":");
        out.push_str(if self.required { "true" } else { "false" });
        out.push('}');
        Ok(out)
    }
}

fn escape_json(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn field_str(out: &mut String, name: &str, value: &str, comma: bool) {
    if comma {
        out.push(',');
    }
    escape_json(out, name);
    out.push(':');
    escape_json(out, value);
}

fn field_opt_num(out: &mut String, name: &str, value: Option<f64>) -> Result<(), ReportError> {
    out.push(',');
    escape_json(out, name);
    out.push(':');
    match value {
        None => out.push_str("null"),
        Some(v) if !v.is_finite() => {
            return Err(ReportError::NonFiniteNumber {
                field: if name == "value" {
                    "value"
                } else if name == "threshold" {
                    "threshold"
                } else {
                    "t"
                },
            });
        }
        Some(v) => {
            let formatted = format!("{:.9}", v);
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            out.push_str(if trimmed.is_empty() || trimmed == "-" {
                "0"
            } else {
                trimmed
            });
        }
    }
    Ok(())
}

pub fn write_record_to(
    dir: &Path,
    layer: Layer,
    record: &Record<'_>,
    run_id: &str,
    run_kind: RunKind,
) -> Result<PathBuf, ReportError> {
    let line = record.to_jsonl(run_id, run_kind)?;
    fs::create_dir_all(dir).map_err(|e| ReportError::Io {
        path: dir.to_path_buf(),
        message: e.to_string(),
    })?;
    let path = dir.join(layer.file_name());
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| ReportError::Io {
            path: path.clone(),
            message: e.to_string(),
        })?;
    writeln!(file, "{line}").map_err(|e| ReportError::Io {
        path: path.clone(),
        message: e.to_string(),
    })?;
    Ok(path)
}

pub fn emit(record: &Record<'_>) -> Result<bool, ReportError> {
    let dir = match std::env::var("ANIM_RUN_DIR") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => return Ok(false),
    };
    let run_id = std::env::var("ANIM_RUN_ID").unwrap_or_else(|_| "local".to_string());
    let kind = std::env::var("ANIM_RUN_KIND")
        .ok()
        .and_then(|v| RunKind::parse(&v))
        .unwrap_or(RunKind::Normal);
    write_record_to(&dir, record.layer, record, &run_id, kind)?;
    Ok(true)
}

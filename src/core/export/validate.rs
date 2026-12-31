pub mod labels;

use super::*;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueCode {
    NoOutputs,
    TooManyOutputs,
    NoEnabled,
    DuplicateId,
    DuplicateSuffix,
    BadName,
    BadSuffix,
    BadPrefix,
    BadTemplateName,
    BadDir,
    CodecContainer,
    OddSize,
    SizeRange,
    BadFps,
    FpsAboveSource(u32),
    BadBitrate,
    BadCrf(u8),
    BadGop,
    AudioRequired,
    BadAudioRate,
    Upscale,
    AlphaUnsupported,
    BadZoom,
    PixelFormatUnsupported,
    TuneUnsupported,
    LosslessNeedsCpu,
    MissingBackgroundImage,
    NoSources,
}

impl IssueCode {
    pub fn severity(self) -> Severity {
        match self {
            Self::Upscale | Self::MissingBackgroundImage | Self::LosslessNeedsCpu => {
                Severity::Warning
            }
            _ => Severity::Error,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub output: String,
    pub code: IssueCode,
}
impl Issue {
    pub fn severity(&self) -> Severity {
        self.code.severity()
    }
    pub fn is_error(&self) -> bool {
        self.severity() == Severity::Error
    }
}

pub fn errors(issues: &[Issue]) -> usize {
    issues.iter().filter(|i| i.is_error()).count()
}

pub fn background_file_issue(set: &ExportSet) -> Option<Issue> {
    for output in set.enabled() {
        if let Background::Image { path } = &output.comp().background {
            if !super::compose::background_image_ok(path) {
                return Some(Issue {
                    output: output.id.clone(),
                    code: IssueCode::MissingBackgroundImage,
                });
            }
        }
    }
    None
}

const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

pub fn reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_uppercase();
    RESERVED.contains(&stem.as_str())
}

pub fn invalid_component(value: &str) -> bool {
    value.is_empty()
        || value.len() > 120
        || value.ends_with(' ')
        || value.ends_with('.')
        || value.contains("..")
        || value.chars().any(|c| {
            (c as u32) < 32 || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
        })
}

fn stems(template: &str) -> bool {
    let mut rest = template.to_owned();
    for key in [
        "{prefix}",
        "{session}",
        "{suffix}",
        "{index}",
        "{name}",
        "{ext}",
    ] {
        rest = rest.replace(key, "");
    }
    !rest.contains('{') && !rest.contains('}') && !rest.trim().is_empty()
}

pub fn validate(set: &ExportSet) -> Vec<Issue> {
    let mut issues = Vec::new();
    if set.outputs.is_empty() {
        issues.push(Issue {
            output: String::new(),
            code: IssueCode::NoOutputs,
        });
        return issues;
    }
    if set.outputs.len() > set.limit() {
        issues.push(Issue {
            output: String::new(),
            code: IssueCode::TooManyOutputs,
        });
    }
    if set.enabled_count() == 0 {
        issues.push(Issue {
            output: String::new(),
            code: IssueCode::NoEnabled,
        });
    }
    let mut ids = std::collections::BTreeSet::new();
    let mut suffixes = std::collections::BTreeSet::new();
    include!("validate_validate_1_body.rsinc");
    issues
}

fn index_of(set: &ExportSet, id: &str) -> usize {
    set.outputs.iter().position(|o| o.id == id).unwrap_or(0)
}

fn has_parent(path: &Path) -> bool {
    path.components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
}

pub fn validate_source(set: &ExportSet, source: (u32, u32), source_fps: u32) -> Vec<Issue> {
    let mut issues = validate(set);
    let source_w = super::frame::even_up(source.0);
    let source_h = super::frame::even_up(source.1);
    for output in set.enabled() {
        let fps = if output.fps_source {
            source_fps
        } else {
            output.fps
        };
        if fps > source_fps {
            issues.push(Issue {
                output: output.id.clone(),
                code: IssueCode::FpsAboveSource(source_fps),
            });
        }
        if let Some((w, h)) = super::frame::output_size(output, Some(source)).known() {
            if w > source_w || h > source_h {
                issues.push(Issue {
                    output: output.id.clone(),
                    code: IssueCode::Upscale,
                });
            }
        }
    }
    issues
}

pub fn round_even(value: u32) -> u32 {
    (value + 1) & !1
}

#[cfg(test)]
mod tests;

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
    pub fn text(self, vi: bool) -> String {
        crate::i18n::labels::issue_code(self, crate::i18n::Language::from_vi(vi))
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
    if set.outputs.len() > MAX_OUTPUTS {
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
    for output in &set.outputs {
        let id = output.id.clone();
        let push = |issues: &mut Vec<Issue>, code| {
            issues.push(Issue {
                output: id.clone(),
                code,
            })
        };
        if output.id.trim().is_empty() || !ids.insert(output.id.to_lowercase()) {
            push(&mut issues, IssueCode::DuplicateId);
        }
        if !output.enabled {
            continue;
        }
        if output.name.trim().is_empty() {
            push(&mut issues, IssueCode::BadName);
        }
        if !output.encode.container.supports(output.encode.codec) {
            push(&mut issues, IssueCode::CodecContainer);
        }
        let comp = output.comp();
        if comp.background.is_transparent()
            && !super::compose::alpha_supported(output.encode.container, output.encode.codec)
        {
            push(&mut issues, IssueCode::AlphaUnsupported);
        }
        if !comp.is_finite() {
            push(&mut issues, IssueCode::BadZoom);
        }
        let (w, h) = (output.width, output.height);
        if !output.follow_source {
            if w % 2 != 0 || h % 2 != 0 {
                push(&mut issues, IssueCode::OddSize);
            }
            if !(16..=7680).contains(&w) || !(16..=7680).contains(&h) {
                push(&mut issues, IssueCode::SizeRange);
            }
        }
        if !(1..=240).contains(&output.fps) {
            push(&mut issues, IssueCode::BadFps);
        }
        let kbps = output.encode.video_kbps;
        if !(100..=200_000).contains(&kbps) {
            push(&mut issues, IssueCode::BadBitrate);
        }
        let enc = match output.encode.encoder {
            Encoder::Cpu => "libx264",
            Encoder::Gpu => "gpu",
            Encoder::Auto => "auto",
        };
        let px = output
            .encode
            .pixel_format
            .resolve(comp.background.is_transparent());
        if px == "yuva420p"
            && !super::compose::alpha_supported(output.encode.container, output.encode.codec)
        {
            push(&mut issues, IssueCode::PixelFormatUnsupported);
        }
        if matches!(px, "yuv444p" | "yuv420p10le") && enc == "gpu" {
            push(&mut issues, IssueCode::PixelFormatUnsupported);
        }
        if output.encode.tune != Tune::None && output.encode.codec != Codec::H264 {
            push(&mut issues, IssueCode::TuneUnsupported);
        }
        if output.encode.lossless && enc == "gpu" {
            push(&mut issues, IssueCode::LosslessNeedsCpu);
        }
        if let RateControl::Crf(q) = output.encode.rate {
            let max = if output.encode.codec == Codec::Vp9 {
                63
            } else {
                51
            };
            if q > max {
                push(&mut issues, IssueCode::BadCrf(q));
            }
        }
        if output.encode.gop > 1200 {
            push(&mut issues, IssueCode::BadGop);
        }
        if output.audio.mode == AudioMode::Required && !crate::settings::Settings::audio_available()
        {
            push(&mut issues, IssueCode::AudioRequired);
        }
        if output.audio.mode != AudioMode::Off && !(32..=512).contains(&output.audio.kbps) {
            push(&mut issues, IssueCode::BadAudioRate);
        }
        let suffix = output.sample_suffix(index_of(set, &output.id));
        if invalid_component(&suffix) || reserved(&suffix) {
            push(&mut issues, IssueCode::BadSuffix);
        } else if !suffixes.insert(suffix.to_lowercase()) {
            push(&mut issues, IssueCode::DuplicateSuffix);
        }
        if !output.file.prefix.is_empty() && invalid_component(&output.file.prefix) {
            push(&mut issues, IssueCode::BadPrefix);
        }
        if !stems(&output.file.name) {
            push(&mut issues, IssueCode::BadTemplateName);
        }
        if let Some(dir) = &output.file.dir {
            if dir.as_os_str().is_empty() || has_parent(dir) {
                push(&mut issues, IssueCode::BadDir);
            }
        }
    }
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

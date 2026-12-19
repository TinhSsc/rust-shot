use super::*;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[allow(dead_code)]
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
    MissingBackgroundImage,
    NoSources,
    TooManySources,
    QualityUnsupported,
}

impl IssueCode {
    pub fn severity(self) -> Severity {
        match self {
            Self::Upscale | Self::MissingBackgroundImage => Severity::Warning,
            _ => Severity::Error,
        }
    }
    pub fn text(self, vi: bool) -> String {
        match (self, vi) {
            (Self::NoOutputs, true) => "Cần ít nhất một đầu ra".into(),
            (Self::NoOutputs, false) => "At least one output is required".into(),
            (Self::TooManyOutputs, true) => "Tối đa 3 đầu ra".into(),
            (Self::TooManyOutputs, false) => "Three outputs at most".into(),
            (Self::NoEnabled, true) => "Bật ít nhất một đầu ra".into(),
            (Self::NoEnabled, false) => "Enable at least one output".into(),
            (Self::DuplicateId, true) => "ID đầu ra bị trùng".into(),
            (Self::DuplicateId, false) => "Duplicate output id".into(),
            (Self::DuplicateSuffix, true) => "Hậu tố tệp bị trùng".into(),
            (Self::DuplicateSuffix, false) => "Duplicate file suffix".into(),
            (Self::BadName, true) => "Tên đầu ra trống".into(),
            (Self::BadName, false) => "Output name is empty".into(),
            (Self::BadSuffix, true) => "Hậu tố có ký tự không hợp lệ".into(),
            (Self::BadSuffix, false) => "Suffix has invalid characters".into(),
            (Self::BadPrefix, true) => "Tiền tố có ký tự không hợp lệ".into(),
            (Self::BadPrefix, false) => "Prefix has invalid characters".into(),
            (Self::BadTemplateName, true) => "Mẫu tên tệp không hợp lệ".into(),
            (Self::BadTemplateName, false) => "File name template is invalid".into(),
            (Self::BadDir, true) => "Thư mục không hợp lệ hoặc chứa ..".into(),
            (Self::BadDir, false) => "Folder is invalid or contains ..".into(),
            (Self::CodecContainer, true) => "Codec không dùng được với container này".into(),
            (Self::CodecContainer, false) => "Codec does not fit this container".into(),
            (Self::OddSize, true) => "Kích thước phải là số chẵn".into(),
            (Self::OddSize, false) => "Size must be even".into(),
            (Self::SizeRange, true) => "Kích thước ngoài khoảng 16–7680".into(),
            (Self::SizeRange, false) => "Size outside 16–7680".into(),
            (Self::BadFps, true) => "FPS ngoài khoảng 1–120".into(),
            (Self::BadFps, false) => "FPS outside 1–120".into(),
            (Self::FpsAboveSource(at), true) => {
                format!("FPS đích cao hơn nguồn ({at} fps)")
            }
            (Self::FpsAboveSource(at), false) => {
                format!("Target FPS is above the source ({at} fps)")
            }
            (Self::BadBitrate, true) => "Bitrate ngoài khoảng 100–100000 kb/s".into(),
            (Self::BadBitrate, false) => "Bitrate outside 100–100000 kbps".into(),
            (Self::BadCrf(q), true) => format!("CRF {q} ngoài khoảng cho phép"),
            (Self::BadCrf(q), false) => format!("CRF {q} is out of range"),
            (Self::BadGop, true) => "GOP phải là 0 (tự động) hoặc 1–1200 khung".into(),
            (Self::BadGop, false) => "GOP must be 0 (auto) or 1–1200 frames".into(),
            (Self::AudioRequired, true) => {
                "Chưa thu được âm thanh nên không thể bắt buộc có tiếng".into()
            }
            (Self::AudioRequired, false) => {
                "Audio capture is not available, so required audio cannot be guaranteed".into()
            }
            (Self::BadAudioRate, true) => "Bitrate âm thanh ngoài khoảng 32–512 kb/s".into(),
            (Self::BadAudioRate, false) => "Audio bitrate outside 32–512 kbps".into(),
            (Self::Upscale, true) => "Đầu ra lớn hơn nguồn, hình sẽ được phóng to".into(),
            (Self::Upscale, false) => {
                "Output is larger than the source and will be upscaled".into()
            }
            (Self::AlphaUnsupported, true) => {
                "Nền trong suốt cần WebM + VP9 (alpha thật). Hãy chuyển định dạng sang WebM + VP9."
                    .into()
            }
            (Self::AlphaUnsupported, false) => {
                "A transparent background needs WebM + VP9 (real alpha). Switch the format to WebM + VP9."
                    .into()
            }
            (Self::BadZoom, true) => "Zoom ngoài khoảng 5%–500%".into(),
            (Self::BadZoom, false) => "Zoom is outside 5%–500%".into(),
            (Self::MissingBackgroundImage, true) => {
                "Không tìm thấy ảnh nền; tạm dùng màu đơn cho tới khi chọn lại.".into()
            }
            (Self::MissingBackgroundImage, false) => {
                "Background image not found; using a solid colour until you pick one.".into()
            }
            (Self::NoSources, true) => "Chưa có nguồn nào được chọn để quay".into(),
            (Self::NoSources, false) => "No source is selected for recording".into(),
            (Self::TooManySources, true) => "Quá nhiều nguồn vượt giới hạn cho phép".into(),
            (Self::TooManySources, false) => "Too many sources for the allowed limit".into(),
            (Self::QualityUnsupported, true) => {
                "Chưa có cấu hình chất lượng nhanh kiểm chứng cho tổ hợp này; hãy dùng tùy chỉnh."
                    .into()
            }
            (Self::QualityUnsupported, false) => {
                "No verified quick-quality setting exists for this combination; use custom."
                    .into()
            }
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
        if !(1..=120).contains(&output.fps) {
            push(&mut issues, IssueCode::BadFps);
        }
        let kbps = output.encode.video_kbps;
        if !(100..=100_000).contains(&kbps) {
            push(&mut issues, IssueCode::BadBitrate);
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
        if output.audio.mode == AudioMode::Required {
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
    for output in set.enabled() {
        let (w, h) = if output.follow_source {
            ((source.0 & !1).max(2), (source.1 & !1).max(2))
        } else {
            (round_even(output.width), round_even(output.height))
        };
        if output.fps > source_fps {
            issues.push(Issue {
                output: output.id.clone(),
                code: IssueCode::FpsAboveSource(source_fps),
            });
        }
        if w > source.0 || h > source.1 {
            issues.push(Issue {
                output: output.id.clone(),
                code: IssueCode::Upscale,
            });
        }
    }
    issues
}

pub fn round_even(value: u32) -> u32 {
    (value + 1) & !1
}

#[cfg(test)]
mod tests;

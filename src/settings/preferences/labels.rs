use super::{LoadIssue, MotionLevel};
use crate::i18n::Language;

pub fn motion_level(m: MotionLevel, lang: Language) -> &'static str {
    match (m, lang) {
        (MotionLevel::System, Language::Vi) => "Theo Windows",
        (MotionLevel::System, Language::En) => "Follow Windows",
        (MotionLevel::Full, Language::Vi) => "Đầy đủ",
        (MotionLevel::Full, Language::En) => "Full",
        (MotionLevel::Reduced, Language::Vi) => "Giảm",
        (MotionLevel::Reduced, Language::En) => "Reduced",
        (MotionLevel::Off, Language::Vi) => "Tắt",
        (MotionLevel::Off, Language::En) => "Off",
    }
}

pub fn load_issue(issue: &LoadIssue, lang: Language) -> String {
    match (issue, lang) {
        (LoadIssue::NewerVersion(v), Language::Vi) => format!(
            "Tệp cấu hình thuộc phiên bản mới hơn ({v}). Đang dùng mặc định và không ghi đè tệp này."
        ),
        (LoadIssue::NewerVersion(v), Language::En) => format!(
            "The settings file is from a newer version ({v}). Running on defaults and keeping the file untouched."
        ),
        (LoadIssue::CorruptRecovered, Language::Vi) => {
            "Tệp cấu hình bị hỏng; đã dùng bản dự phòng hợp lệ gần nhất.".into()
        }
        (LoadIssue::CorruptRecovered, Language::En) => {
            "The settings file was corrupt; restored the last valid backup.".into()
        }
        (LoadIssue::CorruptReset, Language::Vi) => {
            "Tệp cấu hình bị hỏng và không có bản dự phòng; đang dùng mặc định.".into()
        }
        (LoadIssue::CorruptReset, Language::En) => {
            "The settings file was corrupt and no backup was available; using defaults.".into()
        }
        (LoadIssue::BackupRecovered, Language::Vi) => {
            "Đã khôi phục cấu hình từ bản dự phòng hợp lệ gần nhất.".into()
        }
        (LoadIssue::BackupRecovered, Language::En) => {
            "Settings were restored from the last valid backup.".into()
        }
    }
}

impl MotionLevel {
    pub fn label(self, vi: bool) -> &'static str {
        motion_level(self, Language::from_vi(vi))
    }
}
impl LoadIssue {
    pub fn text(&self, vi: bool) -> String {
        load_issue(self, Language::from_vi(vi))
    }
}

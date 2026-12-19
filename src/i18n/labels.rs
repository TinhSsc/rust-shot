use super::Language;
use crate::core::export::{Background, Encoder, FrameLayout, Quality};
use crate::core::shortcuts::Problem;
use crate::settings::preferences::{LoadIssue, MotionLevel};

pub fn quality(q: Quality, lang: Language) -> &'static str {
    match (q, lang) {
        (Quality::Saving, Language::Vi) => "Tiết kiệm",
        (Quality::Saving, Language::En) => "Saving",
        (Quality::Standard, Language::Vi) => "Tiêu chuẩn",
        (Quality::Standard, Language::En) => "Standard",
        (Quality::High, Language::Vi) => "Cao",
        (Quality::High, Language::En) => "High",
        (Quality::VeryHigh, Language::Vi) => "Rất cao",
        (Quality::VeryHigh, Language::En) => "Very high",
        (Quality::Custom, Language::Vi) => "Tuỳ chỉnh",
        (Quality::Custom, Language::En) => "Custom",
    }
}

pub fn encoder(e: Encoder, lang: Language) -> &'static str {
    match (e, lang) {
        (Encoder::Auto, Language::Vi) => "Tự động",
        (Encoder::Auto, Language::En) => "Automatic",
        (Encoder::Cpu, _) => "CPU (x264)",
        (Encoder::Gpu, Language::Vi) => "Phần cứng",
        (Encoder::Gpu, Language::En) => "Hardware",
    }
}

pub fn frame_layout(l: FrameLayout, lang: Language) -> &'static str {
    match (l, lang) {
        (FrameLayout::Contain, Language::Vi) => "Giữ đủ",
        (FrameLayout::Contain, Language::En) => "Contain",
        (FrameLayout::Fill, Language::Vi) => "Đầy khung",
        (FrameLayout::Fill, Language::En) => "Fill",
        (FrameLayout::Top, Language::Vi) => "Lệch trên",
        (FrameLayout::Top, Language::En) => "Top",
        (FrameLayout::Bottom, Language::Vi) => "Lệch dưới",
        (FrameLayout::Bottom, Language::En) => "Bottom",
        (FrameLayout::Free, Language::Vi) => "Tự do",
        (FrameLayout::Free, Language::En) => "Free",
    }
}

pub fn background(b: &Background, lang: Language) -> &'static str {
    match (b, lang) {
        (Background::Blur { .. }, Language::Vi) => "Nền mờ",
        (Background::Blur { .. }, Language::En) => "Blur",
        (Background::Solid { .. }, Language::Vi) => "Màu đơn",
        (Background::Solid { .. }, Language::En) => "Solid",
        (Background::Gradient { .. }, _) => "Gradient",
        (Background::Image { .. }, Language::Vi) => "Ảnh nền",
        (Background::Image { .. }, Language::En) => "Image",
        (Background::Transparent, Language::Vi) => "Trong suốt",
        (Background::Transparent, Language::En) => "Transparent",
    }
}

pub fn theme(theme: u8, lang: Language) -> &'static str {
    match (theme, lang) {
        (1, Language::Vi) => "Sáng",
        (1, Language::En) => "Light",
        (2, Language::Vi) => "Tối",
        (2, Language::En) => "Dark",
        (3, Language::Vi) => "Đêm xanh",
        (3, Language::En) => "Midnight",
        (4, Language::Vi) => "Giấy ấm",
        (4, Language::En) => "Sepia",
        (5, Language::Vi) => "Rừng",
        (5, Language::En) => "Forest",
        (6, Language::Vi) => "Tương phản cao",
        (6, Language::En) => "High contrast",
        (_, Language::Vi) => "Theo Windows",
        (_, Language::En) => "Follow Windows",
    }
}

pub fn platform(platform: &str, lang: Language) -> &'static str {
    match platform {
        "youtube" => "YouTube",
        "tiktok" => "TikTok",
        "instagram" => "Instagram",
        "facebook" => "Facebook",
        "linkedin" => "LinkedIn",
        "x" => "X",
        "vimeo" => "Vimeo",
        "twitch" => "Twitch",
        _ => match lang {
            Language::Vi => "Tuỳ chỉnh",
            Language::En => "Custom",
        },
    }
}

pub fn merged_name(name: &str, lang: Language) -> String {
    match lang {
        Language::Vi => format!("{name} (gộp)"),
        Language::En => format!("{name} (merged)"),
    }
}

#[cfg(test)]
pub fn duplicate_suffix(lang: Language) -> &'static str {
    match lang {
        Language::Vi => "bản sao",
        Language::En => "copy",
    }
}

pub fn problem(p: Problem, lang: Language) -> String {
    match (p, lang) {
        (Problem::MissingModifier, Language::Vi) => {
            "Phím tắt toàn cục cần ít nhất một phím Ctrl, Alt, Shift hoặc Win.".into()
        }
        (Problem::MissingModifier, Language::En) => {
            "A global shortcut needs at least Ctrl, Alt, Shift or Win.".into()
        }
        (Problem::Reserved(r), Language::Vi) => format!(
            "{} do Windows giữ riêng, ứng dụng không đăng ký được.",
            r.detail()
        ),
        (Problem::Reserved(r), Language::En) => {
            format!("{} is reserved by Windows.", r.detail())
        }
        (Problem::Fixed(label), Language::Vi) => format!(
            "{label} là phím cố định của rust-shot, dùng chung sẽ chạy hai hành động."
        ),
        (Problem::Fixed(label), Language::En) => format!(
            "{label} is a fixed rust-shot key; sharing it would run two actions."
        ),
        (Problem::Interference, Language::Vi) => "Phím tắt này thường được dùng trong các ứng dụng khác. Gán toàn cục có thể ảnh hưởng thao tác thông thường.".into(),
        (Problem::Interference, Language::En) => "This shortcut is common in other apps. A global binding may interfere with normal typing.".into(),
        (Problem::AltGr, Language::Vi) => "Tổ hợp Ctrl + Alt có thể do phím AltGr tạo ra trên bàn phím của bạn.".into(),
        (Problem::AltGr, Language::En) => "Ctrl + Alt may be generated by the AltGr key on your keyboard.".into(),
        (Problem::Unsupported, Language::Vi) => "Windows không hỗ trợ đăng ký phím này.".into(),
        (Problem::Unsupported, Language::En) => "Windows cannot register this key.".into(),
    }
}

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

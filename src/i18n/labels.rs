use super::Language;
use crate::core::export::validate::IssueCode;
use crate::core::export::OutputDraft;
use crate::core::export::{
    Background, Encoder, FrameLayout, Intermediate, PixelFormat, Profile, Quality, ScaleFilter,
    SpeedPreset, Tune,
};
use crate::core::shortcuts::Id;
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
        (Quality::Extreme, Language::Vi) => "Cực cao",
        (Quality::Extreme, Language::En) => "Extreme",
        (Quality::Lossless, Language::Vi) => "Tối đa (Lossless)",
        (Quality::Lossless, Language::En) => "Max (Lossless)",
        (Quality::Custom, Language::Vi) => "Tuỳ chỉnh",
        (Quality::Custom, Language::En) => "Custom",
    }
}

pub fn speed_preset(p: SpeedPreset, lang: Language) -> &'static str {
    use SpeedPreset::*;
    match (p, lang) {
        (Auto, Language::Vi) => "Tự động",
        (Auto, Language::En) => "Automatic",
        (Ultrafast, _) => "Ultrafast",
        (Superfast, _) => "Superfast",
        (Veryfast, _) => "Veryfast",
        (Faster, _) => "Faster",
        (Fast, _) => "Fast",
        (Medium, _) => "Medium",
        (Slow, _) => "Slow",
        (Slower, _) => "Slower",
        (Veryslow, _) => "Veryslow",
        (P1, _) => "p1",
        (P2, _) => "p2",
        (P3, _) => "p3",
        (P4, _) => "p4",
        (P5, _) => "p5",
        (P6, _) => "p6",
        (P7, _) => "p7",
        (Realtime, Language::Vi) => "Thời gian thực",
        (Realtime, Language::En) => "Realtime",
        (Good, Language::Vi) => "Tốt",
        (Good, Language::En) => "Good",
        (Best, Language::Vi) => "Tốt nhất",
        (Best, Language::En) => "Best",
    }
}

pub fn tune(t: Tune, lang: Language) -> &'static str {
    match (t, lang) {
        (Tune::None, Language::Vi) => "Không",
        (Tune::None, Language::En) => "None",
        (Tune::Film, Language::Vi) => "Phim",
        (Tune::Film, Language::En) => "Film",
        (Tune::Animation, Language::Vi) => "Hoạt hình",
        (Tune::Animation, Language::En) => "Animation",
        (Tune::Grain, Language::Vi) => "Hạt phim",
        (Tune::Grain, Language::En) => "Grain",
        (Tune::StillImage, Language::Vi) => "Tĩnh",
        (Tune::StillImage, Language::En) => "Still image",
        (Tune::FastDecode, Language::Vi) => "Mã hóa nhanh",
        (Tune::FastDecode, Language::En) => "Fast decode",
    }
}

pub fn pixel_format(p: PixelFormat, lang: Language) -> &'static str {
    match (p, lang) {
        (PixelFormat::Auto, Language::Vi) => "Tự động",
        (PixelFormat::Auto, Language::En) => "Automatic",
        (PixelFormat::Yuv420p10le, _) => "yuv420p10le (10-bit)",
        (PixelFormat::Yuv444p, _) => "yuv444p (4:4:4)",
        (PixelFormat::Yuva420p, _) => "yuva420p (alpha)",
        (PixelFormat::Yuv420p, _) => "yuv420p (8-bit)",
    }
}

pub fn profile(p: Profile, lang: Language) -> &'static str {
    match (p, lang) {
        (Profile::Auto, Language::Vi) => "Tự động",
        (Profile::Auto, Language::En) => "Automatic",
        (Profile::High, _) => "High",
        (Profile::High444, _) => "High 4:4:4",
        (Profile::Vp90, _) => "Profile 0",
        (Profile::Vp91, _) => "Profile 1",
        (Profile::Vp92, _) => "Profile 2",
        (Profile::Vp93, _) => "Profile 3",
    }
}

pub fn scale_filter(s: ScaleFilter, lang: Language) -> &'static str {
    match (s, lang) {
        (ScaleFilter::Bicubic, Language::Vi) => "Bicubic (mặc định)",
        (ScaleFilter::Bicubic, Language::En) => "Bicubic (default)",
        (ScaleFilter::Lanczos, Language::Vi) => "Lanczos (sắc nét hơn)",
        (ScaleFilter::Lanczos, Language::En) => "Lanczos (sharper)",
        (ScaleFilter::Bilinear, _) => "Bilinear",
    }
}

pub fn intermediate(i: Intermediate, lang: Language) -> &'static str {
    match (i, lang) {
        (Intermediate::Fast, Language::Vi) => "Nhanh",
        (Intermediate::Fast, Language::En) => "Fast",
        (Intermediate::High, Language::Vi) => "Chất lượng cao",
        (Intermediate::High, Language::En) => "High quality",
        (Intermediate::Lossless, Language::Vi) => "Lossless",
        (Intermediate::Lossless, Language::En) => "Lossless",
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
        (7, Language::Vi) => "Cam lửa",
        (7, Language::En) => "Ember",
        (8, Language::Vi) => "Đại dương",
        (8, Language::En) => "Ocean",
        (9, Language::Vi) => "Đơn sắc",
        (9, Language::En) => "Mono",
        (10, Language::Vi) => "Hồng phấn",
        (10, Language::En) => "Blush",
        (11, _) => "Catppuccin Mocha",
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

pub fn display_name(output_id: &str, preset_id: &str, lang: Language) -> String {
    let platform_id = preset_id.split('.').next().unwrap_or(preset_id);
    if platform_id != "custom" {
        return platform(platform_id, lang).to_owned();
    }
    match (output_id, lang) {
        ("square", Language::Vi) => "Vuông".into(),
        ("square", Language::En) => "Square".into(),
        ("archive", Language::Vi) => "Lưu trữ".into(),
        ("archive", Language::En) => "Archive".into(),
        ("social", Language::Vi) => "Mạng xã hội".into(),
        ("social", Language::En) => "Social".into(),
        ("web", _) => "Web".into(),
        ("reels", _) => "Reels".into(),
        ("feed", Language::Vi) => "Bảng tin".into(),
        ("feed", Language::En) => "Feed".into(),
        ("lesson", Language::Vi) => "Bài giảng".into(),
        ("lesson", Language::En) => "Lesson".into(),
        ("small", Language::Vi) => "Bản nhỏ".into(),
        ("small", Language::En) => "Small".into(),
        ("main", _) => "Video".into(),
        (other, _) => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Video".into(),
            }
        }
    }
}

pub fn template_label(name: &str, lang: Language) -> &str {
    match name {
        "Một lần quay · Ba tỷ lệ" => match lang {
            Language::Vi => "Một lần quay · Ba tỷ lệ",
            Language::En => "One recording · Three ratios",
        },
        "Bài giảng · Chữ rõ" => match lang {
            Language::Vi => "Bài giảng · Chữ rõ",
            Language::En => "Lecture · Clear text",
        },
        "Ba định dạng tệp" => match lang {
            Language::Vi => "Ba định dạng tệp",
            Language::En => "Three file formats",
        },
        "Dọc và bảng tin" => match lang {
            Language::Vi => "Dọc và bảng tin",
            Language::En => "Vertical and feed",
        },
        other => other,
    }
}

pub fn issue_code(code: IssueCode, lang: Language) -> String {
    match (code, lang) {
        (IssueCode::NoOutputs, Language::Vi) => "Cần ít nhất một đầu ra".into(),
        (IssueCode::NoOutputs, Language::En) => "At least one output is required".into(),
        (IssueCode::TooManyOutputs, Language::Vi) => "Tối đa 3 đầu ra".into(),
        (IssueCode::TooManyOutputs, Language::En) => "Three outputs at most".into(),
        (IssueCode::NoEnabled, Language::Vi) => "Bật ít nhất một đầu ra".into(),
        (IssueCode::NoEnabled, Language::En) => "Enable at least one output".into(),
        (IssueCode::DuplicateId, Language::Vi) => "ID đầu ra bị trùng".into(),
        (IssueCode::DuplicateId, Language::En) => "Duplicate output id".into(),
        (IssueCode::DuplicateSuffix, Language::Vi) => "Hậu tố tệp bị trùng".into(),
        (IssueCode::DuplicateSuffix, Language::En) => "Duplicate file suffix".into(),
        (IssueCode::BadName, Language::Vi) => "Tên đầu ra trống".into(),
        (IssueCode::BadName, Language::En) => "Output name is empty".into(),
        (IssueCode::BadSuffix, Language::Vi) => "Hậu tố có ký tự không hợp lệ".into(),
        (IssueCode::BadSuffix, Language::En) => "Suffix has invalid characters".into(),
        (IssueCode::BadPrefix, Language::Vi) => "Tiền tố có ký tự không hợp lệ".into(),
        (IssueCode::BadPrefix, Language::En) => "Prefix has invalid characters".into(),
        (IssueCode::BadTemplateName, Language::Vi) => "Mẫu tên tệp không hợp lệ".into(),
        (IssueCode::BadTemplateName, Language::En) => "File name template is invalid".into(),
        (IssueCode::BadDir, Language::Vi) => "Thư mục không hợp lệ hoặc chứa ..".into(),
        (IssueCode::BadDir, Language::En) => "Folder is invalid or contains ..".into(),
        (IssueCode::CodecContainer, Language::Vi) => "Codec không dùng được với container này".into(),
        (IssueCode::CodecContainer, Language::En) => "Codec does not fit this container".into(),
        (IssueCode::OddSize, Language::Vi) => "Kích thước phải là số chẵn".into(),
        (IssueCode::OddSize, Language::En) => "Size must be even".into(),
        (IssueCode::SizeRange, Language::Vi) => "Kích thước ngoài khoảng 16–7680".into(),
        (IssueCode::SizeRange, Language::En) => "Size outside 16–7680".into(),
        (IssueCode::BadFps, Language::Vi) => "FPS ngoài khoảng 1–240".into(),
        (IssueCode::BadFps, Language::En) => "FPS outside 1–240".into(),
        (IssueCode::FpsAboveSource(at), Language::Vi) => {
            format!("FPS đích cao hơn nguồn ({at} fps)")
        }
        (IssueCode::FpsAboveSource(at), Language::En) => {
            format!("Target FPS is above the source ({at} fps)")
        }
        (IssueCode::PixelFormatUnsupported, Language::Vi) => {
            "Pixel format không hợp với codec/encoder này".into()
        }
        (IssueCode::PixelFormatUnsupported, Language::En) => {
            "Pixel format is not supported by this codec/encoder".into()
        }
        (IssueCode::TuneUnsupported, Language::Vi) => "Tune chỉ dùng cho H.264".into(),
        (IssueCode::TuneUnsupported, Language::En) => "Tune is H.264 only".into(),
        (IssueCode::LosslessNeedsCpu, Language::Vi) => {
            "Lossless dùng CPU tự động; GPU có thể bỏ qua tệp này".into()
        }
        (IssueCode::LosslessNeedsCpu, Language::En) => {
            "Lossless falls back to CPU; GPU may skip this file".into()
        }
        (IssueCode::BadBitrate, Language::Vi) => "Bitrate ngoài khoảng 100–200000 kb/s".into(),
        (IssueCode::BadBitrate, Language::En) => "Bitrate outside 100–200000 kbps".into(),
        (IssueCode::BadCrf(q), Language::Vi) => format!("CRF {q} ngoài khoảng cho phép"),
        (IssueCode::BadCrf(q), Language::En) => format!("CRF {q} is out of range"),
        (IssueCode::BadGop, Language::Vi) => "GOP phải là 0 (tự động) hoặc 1–1200 khung".into(),
        (IssueCode::BadGop, Language::En) => "GOP must be 0 (auto) or 1–1200 frames".into(),
        (IssueCode::AudioRequired, Language::Vi) => {
            "Chưa thu được âm thanh nên không thể bắt buộc có tiếng".into()
        }
        (IssueCode::AudioRequired, Language::En) => {
            "Audio capture is not available, so required audio cannot be guaranteed".into()
        }
        (IssueCode::BadAudioRate, Language::Vi) => "Bitrate âm thanh ngoài khoảng 32–512 kb/s".into(),
        (IssueCode::BadAudioRate, Language::En) => "Audio bitrate outside 32–512 kbps".into(),
        (IssueCode::Upscale, Language::Vi) => "Đầu ra lớn hơn nguồn, hình sẽ được phóng to".into(),
        (IssueCode::Upscale, Language::En) => {
            "Output is larger than the source and will be upscaled".into()
        }
        (IssueCode::AlphaUnsupported, Language::Vi) => {
            "Nền trong suốt cần WebM + VP9 (alpha thật). Hãy chuyển định dạng sang WebM + VP9."
                .into()
        }
        (IssueCode::AlphaUnsupported, Language::En) => {
            "A transparent background needs WebM + VP9 (real alpha). Switch the format to WebM + VP9."
                .into()
        }
        (IssueCode::BadZoom, Language::Vi) => "Zoom ngoài khoảng 5%–500%".into(),
        (IssueCode::BadZoom, Language::En) => "Zoom is outside 5%–500%".into(),
        (IssueCode::MissingBackgroundImage, Language::Vi) => {
            "Không tìm thấy ảnh nền; tạm dùng màu đơn cho tới khi chọn lại.".into()
        }
        (IssueCode::MissingBackgroundImage, Language::En) => {
            "Background image not found; using a solid colour until you pick one.".into()
        }
        (IssueCode::NoSources, Language::Vi) => "Chưa có nguồn nào được chọn để quay".into(),
        (IssueCode::NoSources, Language::En) => "No source is selected for recording".into(),
    }
}

pub fn preview_bg(kind: &str, lang: Language) -> &'static str {
    match (kind, lang) {
        ("blur", Language::Vi) => "Nền mờ",
        ("blur", Language::En) => "Blur",
        ("solid", Language::Vi) => "Màu đơn",
        ("solid", Language::En) => "Solid",
        ("gradient", _) => "Gradient",
        ("image", Language::Vi) => "Ảnh nền",
        ("image", Language::En) => "Image",
        (_, Language::Vi) => "Trong suốt",
        (_, Language::En) => "Transparent",
    }
}

pub fn ratio_text(draft: &OutputDraft, lang: Language) -> String {
    if draft.follow_source && crate::core::export::frame::ratio_parts(&draft.ratio).is_none() {
        match lang {
            Language::Vi => "Theo vùng quay".into(),
            Language::En => "Follows capture area".into(),
        }
    } else if !draft.ratio.is_empty() && draft.ratio != "custom" {
        draft.ratio.clone()
    } else {
        crate::core::export::catalog::ratio_label(draft.width, draft.height)
    }
}

pub fn platform_names(lang: Language) -> [(&'static str, &'static str); 9] {
    [
        ("youtube", "YouTube"),
        ("tiktok", "TikTok"),
        ("instagram", "Instagram"),
        ("facebook", "Facebook"),
        ("linkedin", "LinkedIn"),
        ("x", "X"),
        ("vimeo", "Vimeo"),
        ("twitch", "Twitch"),
        ("custom", platform("custom", lang)),
    ]
}

pub fn action_name(id: Id, lang: Language) -> &'static str {
    match (id, lang) {
        (Id::Shot, Language::Vi) => "Chụp vùng",
        (Id::Shot, Language::En) => "Capture area",
        (Id::Record, Language::Vi) => "Bắt đầu quay",
        (Id::Record, Language::En) => "Start recording",
        (Id::Pause, Language::Vi) => "Tạm dừng",
        (Id::Pause, Language::En) => "Pause",
        (Id::Stop, Language::Vi) => "Dừng quay",
        (Id::Stop, Language::En) => "Stop recording",
        (Id::Show, Language::Vi) => "Mở rust-shot",
        (Id::Show, Language::En) => "Show rust-shot",
        (Id::AddSession, Language::Vi) => "Thêm phiên quay",
        (Id::AddSession, Language::En) => "Add recording session",
        (Id::ToggleShow, Language::Vi) => "Hiện/ẩn rust-shot",
        (Id::ToggleShow, Language::En) => "Show/hide rust-shot",
        (Id::Collapse, Language::Vi) => "Thu gọn thanh NAV",
        (Id::Collapse, Language::En) => "Collapse NAV bar",
        (Id::Expand, Language::Vi) => "Mở rộng thanh NAV",
        (Id::Expand, Language::En) => "Expand NAV bar",
    }
}

pub fn update_error(code: &str, lang: Language) -> &'static str {
    match (code, lang) {
        ("network", Language::Vi) => "Không kết nối được mạng.",
        ("network", Language::En) => "No network connection.",
        ("timeout", Language::Vi) => "Hết thời gian chờ.",
        ("timeout", Language::En) => "Timed out.",
        ("too-large", Language::Vi) => "Dữ liệu cập nhật quá lớn.",
        ("too-large", Language::En) => "Update data is too large.",
        ("invalid-feed", Language::Vi) => "Nguồn cập nhật không hợp lệ.",
        ("invalid-feed", Language::En) => "The update source is invalid.",
        ("wrong-identity", Language::Vi) => "Nguồn cập nhật không khớp ứng dụng.",
        ("wrong-identity", Language::En) => "The update source does not match this app.",
        ("unsupported-url", Language::Vi) => "Địa chỉ cập nhật không được hỗ trợ.",
        ("unsupported-url", Language::En) => "The update address is not supported.",
        ("not-installed", Language::Vi) => "Bản cài đặt không được quản lý bởi Velopack.",
        ("not-installed", Language::En) => "This installation is not managed by Velopack.",
        (_, Language::Vi) => "Không xác định được nguyên nhân.",
        (_, Language::En) => "Unknown cause.",
    }
}
pub fn update_channel(tag_channel: bool, lang: Language) -> &'static str {
    match (tag_channel, lang) {
        (false, _) => "Beta",
        (true, Language::Vi) => "Ổn định",
        (true, Language::En) => "Stable",
    }
}

/// Concrete reason shown when FFmpeg download or installation stops.
pub fn ffmpeg_error(e: crate::core::ffmpeg::Error, lang: Language) -> &'static str {
    use crate::core::ffmpeg::Error;
    let t = super::text(lang == Language::Vi);
    match e {
        Error::Network => t.ffmpeg_error_network,
        Error::Timeout => t.ffmpeg_error_timeout,
        Error::TooLarge => t.ffmpeg_error_too_large,
        Error::Io => t.ffmpeg_error_io,
        Error::Checksum => t.ffmpeg_error_checksum,
        Error::Archive => t.ffmpeg_error_archive,
        Error::Incompatible => t.ffmpeg_error_incompatible,
        Error::Missing => t.ffmpeg_error_missing,
        Error::Busy => t.ffmpeg_error_busy,
        Error::Cancelled => t.ffmpeg_error_network,
    }
}

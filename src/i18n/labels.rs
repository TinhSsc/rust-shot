pub mod export_options;
pub mod issue_code;
pub mod preferences;
pub mod shortcuts;

use super::Language;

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

pub fn ratio_follow_source(lang: Language) -> &'static str {
    match lang {
        Language::Vi => "Theo vùng quay",
        Language::En => "Follows capture area",
    }
}

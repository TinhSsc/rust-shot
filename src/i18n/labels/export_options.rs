use super::Language;

pub fn quality(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Saving", Language::Vi) => "Tiết kiệm",
        ("Saving", Language::En) => "Saving",
        ("Standard", Language::Vi) => "Tiêu chuẩn",
        ("Standard", Language::En) => "Standard",
        ("High", Language::Vi) => "Cao",
        ("High", Language::En) => "High",
        ("VeryHigh", Language::Vi) => "Rất cao",
        ("VeryHigh", Language::En) => "Very high",
        ("Extreme", Language::Vi) => "Cực cao",
        ("Extreme", Language::En) => "Extreme",
        ("Lossless", Language::Vi) => "Tối đa (Lossless)",
        ("Lossless", Language::En) => "Max (Lossless)",
        ("Custom", Language::Vi) => "Tuỳ chỉnh",
        ("Custom", Language::En) => "Custom",
        (_, _) => "",
    }
}

pub fn speed_preset(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Auto", Language::Vi) => "Tự động",
        ("Auto", Language::En) => "Automatic",
        ("Ultrafast", _) => "Ultrafast",
        ("Superfast", _) => "Superfast",
        ("Veryfast", _) => "Veryfast",
        ("Faster", _) => "Faster",
        ("Fast", _) => "Fast",
        ("Medium", _) => "Medium",
        ("Slow", _) => "Slow",
        ("Slower", _) => "Slower",
        ("Veryslow", _) => "Veryslow",
        ("P1", _) => "p1",
        ("P2", _) => "p2",
        ("P3", _) => "p3",
        ("P4", _) => "p4",
        ("P5", _) => "p5",
        ("P6", _) => "p6",
        ("P7", _) => "p7",
        ("Realtime", Language::Vi) => "Thời gian thực",
        ("Realtime", Language::En) => "Realtime",
        ("Good", Language::Vi) => "Tốt",
        ("Good", Language::En) => "Good",
        ("Best", Language::Vi) => "Tốt nhất",
        ("Best", Language::En) => "Best",
        (_, _) => "",
    }
}

pub fn tune(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("None", Language::Vi) => "Không",
        ("None", Language::En) => "None",
        ("Film", Language::Vi) => "Phim",
        ("Film", Language::En) => "Film",
        ("Animation", Language::Vi) => "Hoạt hình",
        ("Animation", Language::En) => "Animation",
        ("Grain", Language::Vi) => "Hạt phim",
        ("Grain", Language::En) => "Grain",
        ("StillImage", Language::Vi) => "Tĩnh",
        ("StillImage", Language::En) => "Still image",
        ("FastDecode", Language::Vi) => "Mã hóa nhanh",
        ("FastDecode", Language::En) => "Fast decode",
        (_, _) => "",
    }
}

pub fn pixel_format(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Auto", Language::Vi) => "Tự động",
        ("Auto", Language::En) => "Automatic",
        ("Yuv420p10le", _) => "yuv420p10le (10-bit)",
        ("Yuv444p", _) => "yuv444p (4:4:4)",
        ("Yuva420p", _) => "yuva420p (alpha)",
        ("Yuv420p", _) => "yuv420p (8-bit)",
        (_, _) => "",
    }
}

pub fn profile(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Auto", Language::Vi) => "Tự động",
        ("Auto", Language::En) => "Automatic",
        ("High", _) => "High",
        ("High444", _) => "High 4:4:4",
        ("Vp90", _) => "Profile 0",
        ("Vp91", _) => "Profile 1",
        ("Vp92", _) => "Profile 2",
        ("Vp93", _) => "Profile 3",
        (_, _) => "",
    }
}

pub fn scale_filter(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Bicubic", Language::Vi) => "Bicubic (mặc định)",
        ("Bicubic", Language::En) => "Bicubic (default)",
        ("Lanczos", Language::Vi) => "Lanczos (sắc nét hơn)",
        ("Lanczos", Language::En) => "Lanczos (sharper)",
        ("Bilinear", _) => "Bilinear",
        (_, _) => "",
    }
}

pub fn intermediate(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Fast", Language::Vi) => "Nhanh",
        ("Fast", Language::En) => "Fast",
        ("High", Language::Vi) => "Chất lượng cao",
        ("High", Language::En) => "High quality",
        ("Lossless", Language::Vi) => "Lossless",
        ("Lossless", Language::En) => "Lossless",
        (_, _) => "",
    }
}

pub fn encoder(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Auto", Language::Vi) => "Tự động",
        ("Auto", Language::En) => "Automatic",
        ("Cpu", _) => "CPU (x264)",
        ("Gpu", Language::Vi) => "Phần cứng",
        ("Gpu", Language::En) => "Hardware",
        (_, _) => "",
    }
}

pub fn frame_layout(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Contain", Language::Vi) => "Giữ đủ",
        ("Contain", Language::En) => "Contain",
        ("Fill", Language::Vi) => "Đầy khung",
        ("Fill", Language::En) => "Fill",
        ("Top", Language::Vi) => "Lệch trên",
        ("Top", Language::En) => "Top",
        ("Bottom", Language::Vi) => "Lệch dưới",
        ("Bottom", Language::En) => "Bottom",
        ("Free", Language::Vi) => "Tự do",
        ("Free", Language::En) => "Free",
        (_, _) => "",
    }
}

pub fn background(key: &str, lang: Language) -> &'static str {
    match (key, lang) {
        ("Blur", Language::Vi) => "Nền mờ",
        ("Blur", Language::En) => "Blur",
        ("Solid", Language::Vi) => "Màu đơn",
        ("Solid", Language::En) => "Solid",
        ("Gradient", _) => "Gradient",
        ("Image", Language::Vi) => "Ảnh nền",
        ("Image", Language::En) => "Image",
        ("Transparent", Language::Vi) => "Trong suốt",
        ("Transparent", Language::En) => "Transparent",
        (_, _) => "",
    }
}

use crate::core::export::{
    Background, Encoder, FrameLayout, Intermediate, PixelFormat, Profile, Quality, ScaleFilter,
    SpeedPreset, Tune,
};
use crate::i18n::Language;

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

impl Quality {
    pub fn label(self, vi: bool) -> &'static str {
        quality(self, Language::from_vi(vi))
    }
}

impl Encoder {
    pub fn label(self, vi: bool) -> &'static str {
        encoder(self, Language::from_vi(vi))
    }
}

impl SpeedPreset {
    pub fn label(self, vi: bool) -> &'static str {
        speed_preset(self, Language::from_vi(vi))
    }
}

impl Tune {
    pub fn label(self, vi: bool) -> &'static str {
        tune(self, Language::from_vi(vi))
    }
}

impl PixelFormat {
    pub fn label(self, vi: bool) -> &'static str {
        pixel_format(self, Language::from_vi(vi))
    }
}

impl Profile {
    pub fn label(self, vi: bool) -> &'static str {
        profile(self, Language::from_vi(vi))
    }
}

impl ScaleFilter {
    pub fn label(self, vi: bool) -> &'static str {
        scale_filter(self, Language::from_vi(vi))
    }
}

impl Intermediate {
    pub fn label(self, vi: bool) -> &'static str {
        intermediate(self, Language::from_vi(vi))
    }
}

impl FrameLayout {
    pub fn label(self, vi: bool) -> &'static str {
        frame_layout(self, Language::from_vi(vi))
    }
}

impl Background {
    pub fn label(&self, vi: bool) -> &'static str {
        background(self, Language::from_vi(vi))
    }
}

use crate::core::export::{
    Background, Encoder, FrameLayout, Intermediate, PixelFormat, Profile, Quality, ScaleFilter,
    SpeedPreset, Tune,
};
use crate::i18n::Language;

impl Quality {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::quality(&format!("{self:?}"), Language::from_vi(vi))
    }
}

impl SpeedPreset {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::speed_preset(
            &format!("{self:?}"),
            Language::from_vi(vi),
        )
    }
}

impl Tune {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::tune(&format!("{self:?}"), Language::from_vi(vi))
    }
}

impl PixelFormat {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::pixel_format(
            &format!("{self:?}"),
            Language::from_vi(vi),
        )
    }
}

impl Profile {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::profile(&format!("{self:?}"), Language::from_vi(vi))
    }
}

impl ScaleFilter {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::scale_filter(
            &format!("{self:?}"),
            Language::from_vi(vi),
        )
    }
}

impl Intermediate {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::intermediate(
            &format!("{self:?}"),
            Language::from_vi(vi),
        )
    }
}

impl Encoder {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::encoder(&format!("{self:?}"), Language::from_vi(vi))
    }
}

impl FrameLayout {
    pub fn label(self, vi: bool) -> &'static str {
        crate::i18n::labels::export_options::frame_layout(
            &format!("{self:?}"),
            Language::from_vi(vi),
        )
    }
}

impl Background {
    pub fn label(&self, vi: bool) -> &'static str {
        let key = match self {
            Self::Blur { .. } => "Blur",
            Self::Solid { .. } => "Solid",
            Self::Gradient { .. } => "Gradient",
            Self::Image { .. } => "Image",
            Self::Transparent => "Transparent",
        };
        crate::i18n::labels::export_options::background(key, Language::from_vi(vi))
    }
}

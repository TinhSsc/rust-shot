use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FrameLayout {
    #[default]
    Contain,
    Fill,
    Top,
    Bottom,
    Free,
}
impl FrameLayout {
    #[allow(dead_code)]
    pub fn key(self) -> &'static str {
        match self {
            Self::Contain => "contain",
            Self::Fill => "fill",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Free => "free",
        }
    }
    pub fn label(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Contain, true) => "Giữ đủ",
            (Self::Contain, false) => "Contain",
            (Self::Fill, true) => "Đầy khung",
            (Self::Fill, false) => "Fill",
            (Self::Top, true) => "Lệch trên",
            (Self::Top, false) => "Top",
            (Self::Bottom, true) => "Lệch dưới",
            (Self::Bottom, false) => "Bottom",
            (Self::Free, true) => "Tự do",
            (Self::Free, false) => "Free",
        }
    }
    pub fn all() -> [Self; 5] {
        [
            Self::Fill,
            Self::Contain,
            Self::Top,
            Self::Bottom,
            Self::Free,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Background {
    Blur { amount: f32 },
    Solid { color: [u8; 3] },
    Gradient { a: [u8; 3], b: [u8; 3] },
    Image { path: PathBuf },
    Transparent,
}
impl Default for Background {
    fn default() -> Self {
        Self::Solid { color: [0, 0, 0] }
    }
}
impl Background {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Blur { .. } => "blur",
            Self::Solid { .. } => "solid",
            Self::Gradient { .. } => "gradient",
            Self::Image { .. } => "image",
            Self::Transparent => "transparent",
        }
    }
    pub fn label(&self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Blur { .. }, true) => "Nền mờ",
            (Self::Blur { .. }, false) => "Blur",
            (Self::Solid { .. }, true) => "Màu đơn",
            (Self::Solid { .. }, false) => "Solid",
            (Self::Gradient { .. }, true) => "Gradient",
            (Self::Gradient { .. }, false) => "Gradient",
            (Self::Image { .. }, true) => "Ảnh nền",
            (Self::Image { .. }, false) => "Image",
            (Self::Transparent, true) => "Trong suốt",
            (Self::Transparent, false) => "Transparent",
        }
    }
    pub fn blur_amount(&self) -> f32 {
        match self {
            Self::Blur { amount } => amount.clamp(0., 35.),
            _ => 12.,
        }
    }
    pub fn is_transparent(&self) -> bool {
        matches!(self, Self::Transparent)
    }
    pub fn solid(&self) -> [u8; 3] {
        match self {
            Self::Solid { color } => *color,
            Self::Gradient { a, .. } => *a,
            _ => [0, 0, 0],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Composition {
    pub layout: FrameLayout,
    pub offset: [f32; 2],
    pub zoom: f32,
    pub background: Background,
    pub snap: bool,
}
impl Default for Composition {
    fn default() -> Self {
        Self {
            layout: FrameLayout::Contain,
            offset: [0.0, 0.0],
            zoom: 1.0,
            background: Background::default(),
            snap: true,
        }
    }
}
impl Composition {
    pub fn sanitize(&mut self) {
        if !self.zoom.is_finite() {
            self.zoom = 1.0;
        }
        self.zoom = self.zoom.clamp(0.05, 5.0);
        for v in &mut self.offset {
            if !v.is_finite() {
                *v = 0.0;
            }
            *v = v.clamp(-100.0, 100.0);
        }
        if let Background::Blur { amount } = self.background {
            let a = if amount.is_finite() { amount } else { 12. };
            self.background = Background::Blur {
                amount: a.clamp(0., 35.),
            };
        }
    }
    pub fn is_finite(&self) -> bool {
        self.zoom.is_finite() && self.offset.iter().all(|v| v.is_finite())
    }
}

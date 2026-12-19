use windows_sys::Win32::UI::{
    Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
    WindowsAndMessaging::{
        SystemParametersInfoW, NONCLIENTMETRICSW, SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST,
        SPI_GETNONCLIENTMETRICS,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemAccessibility {
    pub client_area_animation: bool,
    pub high_contrast: bool,
    pub font_scale: f32,
}

pub fn read() -> SystemAccessibility {
    let mut animation = 1i32;
    let animation_ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut animation as *mut _ as *mut _,
            0,
        )
    } != 0;
    let mut hc: HIGHCONTRASTW = unsafe { std::mem::zeroed() };
    hc.cbSize = std::mem::size_of::<HIGHCONTRASTW>() as u32;
    let hc_ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            &mut hc as *mut _ as *mut _,
            0,
        )
    } != 0;
    let mut metrics: NONCLIENTMETRICSW = unsafe { std::mem::zeroed() };
    metrics.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32;
    let metrics_ok = unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            &mut metrics as *mut _ as *mut _,
            0,
        )
    } != 0;
    let font_height = if metrics_ok {
        metrics.lfMessageFont.lfHeight.abs().max(9) as f32
    } else {
        12.0
    };
    SystemAccessibility {
        client_area_animation: !animation_ok || animation != 0,
        high_contrast: hc_ok && (hc.dwFlags & HCF_HIGHCONTRASTON) != 0,
        font_scale: (font_height / 12.0).clamp(0.8, 2.0),
    }
}

pub fn animations_enabled() -> bool {
    read().client_area_animation
}

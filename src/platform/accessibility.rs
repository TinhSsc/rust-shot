use std::sync::{OnceLock, RwLock};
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

fn system_read() -> SystemAccessibility {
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

pub struct AccessibilityCache {
    value: SystemAccessibility,
}

impl AccessibilityCache {
    pub fn new() -> Self {
        Self {
            value: system_read(),
        }
    }
    #[cfg(test)]
    pub fn for_test(value: SystemAccessibility) -> Self {
        Self { value }
    }
    pub fn current(&self) -> SystemAccessibility {
        self.value
    }
    pub fn refresh_with(&mut self, fresh: SystemAccessibility) -> bool {
        let changed = self.value != fresh;
        self.value = fresh;
        changed
    }
}

fn cache() -> &'static RwLock<AccessibilityCache> {
    static CACHE: OnceLock<RwLock<AccessibilityCache>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(AccessibilityCache::new()))
}

pub fn read() -> SystemAccessibility {
    match cache().read() {
        Ok(guard) => guard.current(),
        Err(poisoned) => poisoned.into_inner().current(),
    }
}

pub fn refresh() -> SystemAccessibility {
    let fresh = system_read();
    match cache().write() {
        Ok(mut guard) => {
            guard.refresh_with(fresh);
            guard.current()
        }
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            guard.refresh_with(fresh);
            guard.current()
        }
    }
}

pub fn animations_enabled() -> bool {
    read().client_area_animation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_keeps_value_until_refresh_and_reports_change() {
        let a = SystemAccessibility {
            client_area_animation: true,
            high_contrast: false,
            font_scale: 1.0,
        };
        let b = SystemAccessibility {
            client_area_animation: false,
            ..a
        };
        let mut c = AccessibilityCache::for_test(a);
        assert_eq!(c.current(), a);
        assert!(!c.refresh_with(a));
        assert_eq!(c.current(), a);
        assert!(c.refresh_with(b));
        assert_eq!(c.current(), b);
        assert!(!c.refresh_with(b));
    }
}

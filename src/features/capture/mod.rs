use crate::Region;
use image::RgbaImage;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::*;

pub fn screenshot(area: Region, t: &crate::i18n::Text) -> Result<RgbaImage, String> {
    let (w, h) = (area.w, area.h);
    let mut bitmap = crate::platform::bitmap::Bitmap::new(w, h).map_err(|e| e.to_string())?;
    unsafe {
        let dc = GetDC(null_mut());
        if dc.is_null() {
            return Err(t.read_fail.into());
        }
        let ok = BitBlt(
            bitmap.dc,
            0,
            0,
            w,
            h,
            dc,
            area.x,
            area.y,
            SRCCOPY | CAPTUREBLT,
        );
        ReleaseDC(null_mut(), dc);
        if ok == 0 {
            return Err(t.capture_fail.into());
        }
    }
    Ok(rgba_from_pixels(bitmap.pixels(), w as u32, h as u32))
}

/// Captures a single window by identity with Windows Graphics Capture so
/// occluding windows are not included. No screen-region fallback is used.
pub fn screenshot_window(
    hwnd: u64,
    area: Region,
    t: &crate::i18n::Text,
) -> Result<RgbaImage, String> {
    let (w, h) = (area.w, area.h);
    let mut bitmap = crate::platform::bitmap::Bitmap::new(w, h).map_err(|e| e.to_string())?;
    let mut capturer = crate::platform::window_capture::WindowCapturer::new(hwnd, false)
        .map_err(|_| t.capture_fail.to_owned())?;
    if !capturer.grab(&mut bitmap) {
        return Err(t.capture_fail.into());
    }
    Ok(rgba_from_pixels(bitmap.pixels(), w as u32, h as u32))
}
pub(crate) fn rgba_from_pixels(pixels: &[u32], w: u32, h: u32) -> RgbaImage {
    let raw = unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast::<u8>(), pixels.len() * 4) };
    let mut bytes = raw.to_vec();
    for p in bytes.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    RgbaImage::from_raw(w, h, bytes).unwrap()
}
pub fn copy(img: &RgbaImage) -> Result<(), String> {
    crate::platform::clipboard::copy_image(img, true)
}
pub fn copy_with(img: &RgbaImage, protect: bool) -> Result<(), String> {
    crate::platform::clipboard::copy_image(img, protect)
}
mod deliver;
mod save;
pub mod selftest;
pub use deliver::Output;
#[cfg(test)]
pub use save::save;
pub(crate) use save::save_quality;
#[cfg(test)]
mod tests;

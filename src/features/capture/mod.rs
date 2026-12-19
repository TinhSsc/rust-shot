use crate::Region;
use image::RgbaImage;
use std::{path::Path, ptr::null_mut};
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
    let mut bytes = bitmap.bytes().to_vec();
    for p in bytes.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    Ok(RgbaImage::from_raw(w as u32, h as u32, bytes).unwrap())
}
pub struct Output {
    pub image: std::sync::Arc<RgbaImage>,
    pub saved: Option<Result<std::path::PathBuf, String>>,
    pub copied: Option<Result<(), String>>,
}
pub fn copy(img: &RgbaImage) -> Result<(), String> {
    crate::platform::clipboard::copy_image(img, true)
}
pub fn copy_with(img: &RgbaImage, protect: bool) -> Result<(), String> {
    crate::platform::clipboard::copy_image(img, protect)
}
#[cfg(test)]
pub fn save(img: &RgbaImage, path: &Path) -> Result<std::path::PathBuf, String> {
    save_quality(img, path, 90)
}
pub fn save_quality(
    img: &RgbaImage,
    path: &Path,
    quality: u8,
) -> Result<std::path::PathBuf, String> {
    use std::fs;
    let format = image::ImageFormat::from_path(path).map_err(|e| e.to_string())?;
    if !matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
    ) {
        return Err("PNG / JPG / WebP".into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = fs::File::create_new(path).map_err(|e| e.to_string())?;
    let result: Result<(), String> = if format == image::ImageFormat::Jpeg {
        let mut flat =
            image::RgbImage::from_pixel(img.width(), img.height(), image::Rgb([255, 255, 255]));
        for (dst, src) in flat.pixels_mut().zip(img.pixels()) {
            let a = src[3] as u32;
            for i in 0..3 {
                dst[i] = ((src[i] as u32 * a + 255 * (255 - a)) / 255) as u8;
            }
        }
        let mut out = Vec::new();
        let mut enc =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100));
        enc.encode(
            flat.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| e.to_string())?;
        std::io::Write::write_all(&mut file, &out).map_err(|e| e.to_string())
    } else {
        img.write_to(&mut file, format).map_err(|e| e.to_string())
    };
    result?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    let decoded = image::open(path).map_err(|e| format!("verify failed: {e}"))?;
    if decoded.width() != img.width() || decoded.height() != img.height() {
        let _ = fs::remove_file(path);
        return Err("verify failed: size mismatch".into());
    }
    Ok(path.into())
}

impl Output {
    #[cfg(test)]
    pub fn deliver(
        img: RgbaImage,
        path: Option<&Path>,
        clipboard: bool,
        copy_fn: impl FnOnce(&RgbaImage) -> Result<(), String>,
    ) -> Self {
        let copied = clipboard.then(|| copy_fn(&img));
        let saved = path.map(|p| save(&img, p));
        Self {
            image: std::sync::Arc::new(img),
            saved,
            copied,
        }
    }
    pub fn deliver_with(
        img: RgbaImage,
        path: Option<&Path>,
        clipboard: bool,
        protect: bool,
        quality: u8,
    ) -> Self {
        let copied = clipboard.then(|| copy_with(&img, protect));
        let saved = path.map(|p| save_quality(&img, p, quality));
        Self {
            image: std::sync::Arc::new(img),
            saved,
            copied,
        }
    }
}

#[cfg(test)]
mod tests;

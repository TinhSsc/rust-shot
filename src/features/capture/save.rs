use image::RgbaImage;
use std::path::Path;

pub(crate) fn save_quality(
    img: &RgbaImage,
    path: &Path,
    quality: u8,
) -> Result<std::path::PathBuf, String> {
    save_impl(img, path, quality)
}
#[cfg(test)]
pub fn save(img: &RgbaImage, path: &Path) -> Result<std::path::PathBuf, String> {
    save_quality(img, path, 90)
}
fn save_impl(img: &RgbaImage, path: &Path, quality: u8) -> Result<std::path::PathBuf, String> {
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

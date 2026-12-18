use crate::Region;
use arboard::{Clipboard, ImageData};
use image::RgbaImage;
use std::{borrow::Cow, path::Path, ptr::null_mut};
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
    Clipboard::new()
        .and_then(|mut c| {
            c.set_image(ImageData {
                width: img.width() as _,
                height: img.height() as _,
                bytes: Cow::Borrowed(img.as_raw()),
            })
        })
        .map_err(|e| e.to_string())
}
pub fn save(img: &RgbaImage, path: &Path) -> Result<std::path::PathBuf, String> {
    use std::fs;
    let format = image::ImageFormat::from_path(path).map_err(|e| e.to_string())?;
    if !matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
    ) {
        return Err("PNG / JPG / WebP".into());
    }
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let mut file = fs::File::create_new(path).map_err(|e| e.to_string())?;
    let result = if format == image::ImageFormat::Jpeg {
        image::DynamicImage::ImageRgba8(img.clone())
            .to_rgb8()
            .write_to(&mut file, format)
    } else {
        img.write_to(&mut file, format)
    };
    result.map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    Ok(path.into())
}

#[test]
fn formats_and_file_failure() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let img = RgbaImage::from_pixel(24, 22, image::Rgba([20, 40, 60, 255]));
    for ext in ["png", "webp", "jpg"] {
        let path = dir.join(format!("shot.{ext}"));
        assert!(save(&img, &path).is_ok());
        assert!(save(&img, &path).is_err());
        assert_eq!(
            image::open(&path).unwrap().to_rgba8().dimensions(),
            img.dimensions()
        );
        assert!(save(&img, &path.join("file.png")).is_err());
    }
}

impl Output {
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
}
#[test]
fn independent_destinations() {
    let img = RgbaImage::from_pixel(24, 22, image::Rgba([20, 40, 60, 255]));
    let path = std::env::temp_dir().join(format!(
        "rust-shot-partial-{}.png",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let disk = Output::deliver(img.clone(), Some(&path), true, |_| Err("busy".into()));
    assert!(disk.copied.unwrap().is_err());
    assert_eq!(disk.saved.unwrap().unwrap(), path);
    for success in [true, false] {
        let result = Output::deliver(
            img.clone(),
            Some(&path.join("invalid.png")),
            true,
            |pixels| {
                assert_eq!(pixels, &img);
                if success {
                    Ok(())
                } else {
                    Err("busy".into())
                }
            },
        );
        assert_eq!(result.copied.unwrap().is_ok(), success);
        assert!(result.saved.unwrap().is_err());
        assert_eq!(*result.image, img);
    }
}

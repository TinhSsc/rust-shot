#[cfg(test)]
use super::save;
use super::{copy_with, save_quality};
use image::RgbaImage;
use std::path::Path;

pub struct Output {
    pub image: std::sync::Arc<RgbaImage>,
    pub saved: Option<Result<std::path::PathBuf, String>>,
    pub copied: Option<Result<(), String>>,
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
        Self::deliver_with_fns(
            img,
            path,
            clipboard,
            |image| copy_with(image, protect),
            |image, p| save_quality(image, p, quality),
        )
    }
    pub(super) fn deliver_with_fns<C, S>(
        img: RgbaImage,
        path: Option<&Path>,
        clipboard: bool,
        copy_fn: C,
        save_fn: S,
    ) -> Self
    where
        C: FnOnce(&RgbaImage) -> Result<(), String> + Send,
        S: FnOnce(&RgbaImage, &Path) -> Result<std::path::PathBuf, String> + Send,
    {
        let image = std::sync::Arc::new(img);
        let (copied, saved) = std::thread::scope(|scope| {
            let save = path.map(|p| {
                let image = &image;
                scope.spawn(move || save_fn(image, p))
            });
            let copied = clipboard.then(|| copy_fn(&image));
            let saved = save.map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err("save worker panicked".into()))
            });
            (copied, saved)
        });
        Self {
            image,
            saved,
            copied,
        }
    }
}

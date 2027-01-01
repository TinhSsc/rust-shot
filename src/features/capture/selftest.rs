//! On-demand capture self-test: grabs a small screen area (and optionally a
//! window), checks for thin white borders left by an overlay, and verifies the
//! most recent video. It never writes user files or logs pixel data.

use crate::Region;
use image::RgbaImage;
use std::path::Path;

pub struct Report {
    pub screen: Result<(), String>,
    pub window: Option<Result<(), String>>,
    pub border: Vec<String>,
    pub video: Option<Result<(), String>>,
    pub size: Option<(u32, u32)>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.screen.is_ok()
            && self.window.as_ref().is_none_or(|w| w.is_ok())
            && self.border.is_empty()
            && self.video.as_ref().is_none_or(|v| v.is_ok())
    }
    pub fn summary(&self, t: &crate::i18n::Text) -> (String, String) {
        let mut parts = Vec::new();
        parts.push(match &self.screen {
            Ok(()) => format!("{}: {}", t.selftest_screen, t.selftest_ok),
            Err(e) => format!("{}: {e}", t.selftest_screen),
        });
        if let Some(window) = &self.window {
            parts.push(match window {
                Ok(()) => format!("{}: {}", t.selftest_window, t.selftest_ok),
                Err(e) => format!("{}: {e}", t.selftest_window),
            });
        }
        if let Some((w, h)) = self.size {
            parts.push(format!("{w}×{h}"));
        }
        if !self.border.is_empty() {
            parts.push(format!("{}: {}", t.selftest_border, self.border.join(", ")));
        }
        match &self.video {
            Some(Ok(())) => parts.push(format!("{}: {}", t.selftest_video, t.selftest_ok)),
            Some(Err(e)) => parts.push(format!("{}: {e}", t.selftest_video)),
            None => parts.push(t.selftest_no_video.to_owned()),
        }
        let title = if self.ok() {
            t.selftest_passed
        } else {
            t.selftest_failed
        };
        (title.to_owned(), parts.join(" · "))
    }
}

fn is_white(img: &RgbaImage, x: u32, y: u32) -> bool {
    let p = img.get_pixel(x, y);
    p[0] >= 250 && p[1] >= 250 && p[2] >= 250
}

/// Flags a thin, fully white edge only when the adjacent inner row/column has
/// non-white pixels. Scattered white pixels and a fully white image are valid
/// content and are not reported.
pub fn border_warnings(img: &RgbaImage) -> Vec<String> {
    let (w, h) = img.dimensions();
    if w < 8 || h < 8 {
        return Vec::new();
    }
    let band = 3u32.min(w.min(h) / 3).max(1);
    let mut out = Vec::new();
    let top = (0..w).all(|x| is_white(img, x, 0));
    let bottom = (0..w).all(|x| is_white(img, x, h - 1));
    let left = (0..h).all(|y| is_white(img, 0, y));
    let right = (0..h).all(|y| is_white(img, w - 1, y));
    if top && (band..h).any(|y| (0..w).any(|x| !is_white(img, x, y))) {
        out.push("top".into());
    }
    if bottom
        && (0..h - band)
            .rev()
            .any(|y| (0..w).any(|x| !is_white(img, x, y)))
    {
        out.push("bottom".into());
    }
    if left && (band..w).any(|x| (0..h).any(|y| !is_white(img, x, y))) {
        out.push("left".into());
    }
    if right
        && (0..w - band)
            .rev()
            .any(|x| (0..h).any(|y| !is_white(img, x, y)))
    {
        out.push("right".into());
    }
    out
}

pub fn evaluate(
    screen: Result<RgbaImage, String>,
    window: Option<Result<RgbaImage, String>>,
    video: Option<bool>,
) -> Report {
    let mut border = Vec::new();
    let (screen_res, size) = match screen {
        Ok(img) => {
            border.extend(border_warnings(&img));
            let size = Some(img.dimensions());
            (Ok(()), size)
        }
        Err(e) => (Err(e), None),
    };
    let window_res = window.map(|result| match result {
        Ok(img) => {
            let found = border_warnings(&img);
            if found.is_empty() {
                Ok(())
            } else {
                border.extend(found.iter().map(|edge| format!("window:{edge}")));
                Err(format!("border: {}", found.join(", ")))
            }
        }
        Err(e) => Err(e),
    });
    let video = video.map(|ok| {
        if ok {
            Ok(())
        } else {
            Err("verify failed".to_owned())
        }
    });
    Report {
        screen: screen_res,
        window: window_res,
        border,
        video,
        size,
    }
}

pub fn run(
    area: Region,
    window: Option<u64>,
    video: Option<&Path>,
    t: &crate::i18n::Text,
) -> Report {
    let screen = super::screenshot(area, t);
    let window_img = window.map(|hwnd| super::screenshot_window(hwnd, area, t));
    let video_ok = video.map(|path| {
        crate::features::recording::verify_decode(path)
            && crate::features::recording::verify_video(path, "mp4")
    });
    evaluate(screen, window_img, video_ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control_clean() -> RgbaImage {
        let mut img = RgbaImage::from_pixel(64, 64, image::Rgba([20, 30, 40, 255]));
        img.put_pixel(10, 10, image::Rgba([255, 255, 255, 255]));
        img.put_pixel(40, 50, image::Rgba([250, 250, 250, 255]));
        img
    }

    fn control_border() -> RgbaImage {
        let mut img = control_clean();
        for x in 0..64 {
            for y in 0..2 {
                img.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
                img.put_pixel(x, 63 - y, image::Rgba([255, 255, 255, 255]));
            }
        }
        for y in 0..64 {
            for x in 0..2 {
                img.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
                img.put_pixel(63 - x, y, image::Rgba([255, 255, 255, 255]));
            }
        }
        img
    }

    #[test]
    fn clean_sample_and_scattered_white_pixels_are_not_flagged() {
        assert!(border_warnings(&control_clean()).is_empty());
        let white = RgbaImage::from_pixel(64, 64, image::Rgba([255, 255, 255, 255]));
        assert!(border_warnings(&white).is_empty());
    }

    #[test]
    fn thin_white_border_control_sample_is_flagged_on_all_edges() {
        let found = border_warnings(&control_border());
        for edge in ["top", "bottom", "left", "right"] {
            assert!(found.iter().any(|e| e == edge), "{found:?}");
        }
    }

    #[test]
    fn capture_failure_and_verify_failure_are_reported_without_files() {
        let r = evaluate(Err("capture failed".into()), None, Some(false));
        assert!(!r.ok());
        assert!(r.screen.is_err());
        assert!(r.video.as_ref().is_some_and(|v| v.is_err()));
        assert!(r.border.is_empty());
        let ok = evaluate(Ok(control_clean()), Some(Ok(control_clean())), Some(true));
        assert!(ok.ok());
        assert_eq!(ok.size, Some((64, 64)));
        let dirty = evaluate(Ok(control_border()), None, Some(true));
        assert!(!dirty.ok());
        assert_eq!(dirty.border.len(), 4);
    }
}

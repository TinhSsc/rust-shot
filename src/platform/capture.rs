#![allow(dead_code)]
use crate::Region;
use image::RgbaImage;
use std::{mem, ptr::null_mut};
use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    BitBlt,
    Wgc,
    Dxgi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceAvailability {
    Ready,
    Lost,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowIdentity {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub class: String,
}

impl WindowIdentity {
    pub fn capture(hwnd: isize) -> Option<Self> {
        if hwnd == 0 || unsafe { IsWindow(hwnd as HWND) } == 0 {
            return None;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) };
        let mut title = vec![0u16; 256];
        let n = unsafe { GetWindowTextW(hwnd as HWND, title.as_mut_ptr(), title.len() as i32) };
        let mut class = vec![0u16; 128];
        let c = unsafe { GetClassNameW(hwnd as HWND, class.as_mut_ptr(), class.len() as i32) };
        Some(Self {
            hwnd,
            pid,
            title: String::from_utf16_lossy(&title[..n.max(0) as usize]),
            class: String::from_utf16_lossy(&class[..c.max(0) as usize]),
        })
    }
    pub fn status(&self) -> SourceAvailability {
        if unsafe { IsWindow(self.hwnd as HWND) } == 0 {
            return SourceAvailability::Lost;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(self.hwnd as HWND, &mut pid) };
        if pid != self.pid {
            SourceAvailability::Lost
        } else {
            SourceAvailability::Ready
        }
    }
}

pub fn backend() -> Backend {
    Backend::BitBlt
}

pub fn backend_for(source_window: bool) -> Backend {
    if source_window {
        match backend() {
            Backend::Wgc => Backend::Wgc,
            _ => Backend::BitBlt,
        }
    } else {
        backend()
    }
}

pub fn validate_area(area: Region, monitors: &[Region]) -> bool {
    if area.w < 2 || area.h < 2 {
        return false;
    }
    if monitors.is_empty() {
        return true;
    }
    monitors.iter().any(|m| area.intersection(*m) == Some(area))
}

pub fn frame_rect(area: Region) -> Region {
    Region {
        w: area.w & !1,
        h: area.h & !1,
        ..area
    }
}

pub fn tone_map(mut img: RgbaImage) -> RgbaImage {
    let mut peak = 0u8;
    for p in img.pixels() {
        peak = peak.max(p[0]).max(p[1]).max(p[2]);
    }
    if peak > 235 {
        let gain = 235.0 / peak as f32;
        for p in img.pixels_mut() {
            for c in &mut p.0[..3] {
                *c = (*c as f32 * gain).round().min(255.) as u8;
            }
        }
    }
    img
}

pub fn grab_area(area: Region, cursor: bool) -> Result<RgbaImage, String> {
    let (w, h) = (area.w, area.h);
    if w < 2 || h < 2 {
        return Err("invalid area".into());
    }
    let mut bitmap = crate::platform::bitmap::Bitmap::new(w, h).map_err(|e| e.to_string())?;
    unsafe {
        let dc = GetDC(null_mut());
        if dc.is_null() {
            return Err("no desktop dc".into());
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
            return Err("bitblt failed".into());
        }
        if cursor {
            draw_cursor(bitmap.dc, area);
        }
    }
    let mut bytes = bitmap.bytes().to_vec();
    for p in bytes.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    Ok(RgbaImage::from_raw(w as u32, h as u32, bytes).unwrap())
}

fn draw_cursor(dc: HDC, area: Region) {
    unsafe {
        let mut c = CURSORINFO {
            cbSize: mem::size_of::<CURSORINFO>() as u32,
            ..mem::zeroed()
        };
        let mut icon: ICONINFO = mem::zeroed();
        if GetCursorInfo(&mut c) != 0
            && c.flags == CURSOR_SHOWING
            && GetIconInfo(c.hCursor, &mut icon) != 0
        {
            DrawIconEx(
                dc,
                c.ptScreenPos.x - area.x - icon.xHotspot as i32,
                c.ptScreenPos.y - area.y - icon.yHotspot as i32,
                c.hCursor,
                0,
                0,
                0,
                null_mut(),
                DI_NORMAL,
            );
            if !icon.hbmMask.is_null() {
                DeleteObject(icon.hbmMask);
            }
            if !icon.hbmColor.is_null() {
                DeleteObject(icon.hbmColor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Region {
        Region { x, y, w, h }
    }

    #[test]
    fn validate_area_checks_negative_and_dpi_rects() {
        let monitors = [r(-1920, 0, 1920, 1080), r(0, 0, 2560, 1440)];
        assert!(validate_area(r(-500, 20, 300, 200), &monitors));
        assert!(!validate_area(r(-100, 20, 300, 200), &monitors));
        assert!(validate_area(r(2200, 100, 300, 200), &monitors));
        assert!(!validate_area(r(2300, 100, 300, 200), &monitors));
        assert!(!validate_area(r(0, 0, 0, 100), &monitors));
    }

    #[test]
    fn frame_rect_rounds_to_even() {
        assert_eq!(frame_rect(r(0, 0, 101, 77)), r(0, 0, 100, 76));
        assert_eq!(frame_rect(r(-3, 5, 320, 180)), r(-3, 5, 320, 180));
    }

    #[test]
    fn tone_map_tames_bright_hdr_values() {
        let img = RgbaImage::from_pixel(2, 2, image::Rgba([250, 200, 100, 255]));
        let out = tone_map(img);
        assert!(out.get_pixel(0, 0)[0] <= 235);
        assert!(out.get_pixel(0, 0)[1] < 200);
        assert_eq!(out.get_pixel(0, 0)[3], 255);
    }
}

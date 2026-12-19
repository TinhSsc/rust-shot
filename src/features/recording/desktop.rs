use crate::{platform::bitmap::Bitmap, Region};
use std::{mem, ptr::null_mut};
use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub struct Grabber {
    desktop: HDC,
}
impl Grabber {
    pub fn new() -> Self {
        Self {
            desktop: unsafe { GetDC(null_mut()) },
        }
    }
    pub fn grab(&self, frame: &mut Bitmap, r: Region, cursor: bool) -> bool {
        self.grab_with(frame, r, cursor)
    }
    fn grab_with(&self, frame: &mut Bitmap, r: Region, cursor: bool) -> bool {
        unsafe {
            if self.desktop.is_null() {
                return false;
            }
            let ok = BitBlt(
                frame.dc,
                0,
                0,
                r.w,
                r.h,
                self.desktop,
                r.x,
                r.y,
                SRCCOPY | CAPTUREBLT,
            ) != 0;
            if ok && cursor {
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
                        frame.dc,
                        c.ptScreenPos.x - r.x - icon.xHotspot as i32,
                        c.ptScreenPos.y - r.y - icon.yHotspot as i32,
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
            ok
        }
    }
}
impl Drop for Grabber {
    fn drop(&mut self) {
        if !self.desktop.is_null() {
            unsafe {
                ReleaseDC(null_mut(), self.desktop);
            }
        }
    }
}

use crate::{platform::bitmap::Bitmap, Region};
use std::{mem, ptr::null_mut};
use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub fn grab(frame: &mut Bitmap, r: Region, cursor: bool) -> bool {
    unsafe {
        let desktop = GetDC(null_mut());
        if desktop.is_null() {
            return false;
        }
        let ok = BitBlt(
            frame.dc,
            0,
            0,
            r.w,
            r.h,
            desktop,
            r.x,
            r.y,
            SRCCOPY | CAPTUREBLT,
        ) != 0;
        ReleaseDC(null_mut(), desktop);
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

use std::{io, ptr::null_mut};
use windows_sys::Win32::Graphics::Gdi::*;

pub(crate) struct Bitmap {
    pub dc: HDC,
    handle: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    len: usize,
    w: i32,
    h: i32,
}
impl Bitmap {
    pub fn new(w: i32, h: i32) -> io::Result<Self> {
        if w <= 0 || h <= 0 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let len = (w as usize)
            .checked_mul(h as usize)
            .filter(|&n| n <= isize::MAX as usize / 4)
            .ok_or(io::ErrorKind::InvalidInput)?;
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..std::mem::zeroed()
            };
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err(io::Error::last_os_error());
            }
            let mut bits = null_mut();
            let handle = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = if handle.is_null() {
                null_mut()
            } else {
                SelectObject(dc, handle)
            };
            if old.is_null() || bits.is_null() {
                let err = io::Error::last_os_error();
                DeleteDC(dc);
                if !handle.is_null() {
                    DeleteObject(handle);
                }
                return Err(err);
            }
            Ok(Self {
                dc,
                handle,
                old,
                bits: bits.cast(),
                len,
                w,
                h,
            })
        }
    }
    pub fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }
    pub fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.len)
        }
    }
    pub fn bytes(&mut self) -> &[u8] {
        let pixels = self.pixels();
        unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast(), std::mem::size_of_val(pixels)) }
    }
}
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.handle);
            DeleteDC(self.dc);
        }
    }
}

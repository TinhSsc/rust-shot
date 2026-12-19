use arboard::{Clipboard, ImageData};
use image::RgbaImage;
use std::{borrow::Cow, ptr::null_mut, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::{GlobalFree, HANDLE},
    System::{
        DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW,
            SetClipboardData,
        },
        Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE},
    },
};

pub const RETRY_MS: [u64; 4] = [50, 100, 200, 400];

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn set_flag(format: &str) -> bool {
    unsafe {
        let name = wide(format);
        let id = RegisterClipboardFormatW(name.as_ptr());
        if id == 0 {
            return false;
        }
        let handle = GlobalAlloc(GMEM_MOVEABLE, 4);
        if handle.is_null() {
            return false;
        }
        let ptr = GlobalLock(handle);
        if ptr.is_null() {
            GlobalFree(handle);
            return false;
        }
        *(ptr as *mut u32) = 0;
        GlobalUnlock(handle);
        if SetClipboardData(id, handle as HANDLE).is_null() {
            GlobalFree(handle);
            return false;
        }
        true
    }
}

pub fn protect_formats() -> Result<(), String> {
    let mut last = String::new();
    for delay in [0u64].into_iter().chain(RETRY_MS) {
        if delay > 0 {
            thread::sleep(Duration::from_millis(delay));
        }
        unsafe {
            if OpenClipboard(null_mut()) == 0 {
                last = "clipboard busy".into();
                continue;
            }
            let ok = set_flag("CanIncludeInClipboardHistory")
                && set_flag("CanUploadToCloudClipboard")
                && set_flag("ExcludeClipboardContentFromMonitorProcessing");
            CloseClipboard();
            if ok {
                return Ok(());
            }
            last = "clipboard protection flag failed".into();
        }
    }
    Err(last)
}

fn clear_clipboard() {
    unsafe {
        if OpenClipboard(null_mut()) != 0 {
            EmptyClipboard();
            CloseClipboard();
        }
    }
}

pub fn copy_image(img: &RgbaImage, protect: bool) -> Result<(), String> {
    let mut last = String::new();
    for delay in [0u64].into_iter().chain(RETRY_MS) {
        if delay > 0 {
            thread::sleep(Duration::from_millis(delay));
        }
        let result = Clipboard::new().and_then(|mut c| {
            c.set_image(ImageData {
                width: img.width() as _,
                height: img.height() as _,
                bytes: Cow::Borrowed(img.as_raw()),
            })
        });
        match result {
            Ok(()) => {
                if protect {
                    if let Err(e) = protect_formats() {
                        clear_clipboard();
                        return Err(e);
                    }
                }
                return Ok(());
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(last)
}

#[allow(dead_code)]
pub fn retry_delays() -> &'static [u64] {
    &RETRY_MS
}

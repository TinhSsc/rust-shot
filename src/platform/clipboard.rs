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

fn qa_blocked() -> bool {
    crate::instance::qa_active()
}

pub fn protect_formats() -> Result<(), String> {
    if qa_blocked() {
        return Err("clipboard disabled in QA".into());
    }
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

#[cfg(test)]
mod tests {
    #[test]
    fn qa_mode_blocks_clipboard_before_touching_system() {
        let _env = crate::core::export::env_lock();
        let prev = std::env::var_os("RUST_SHOT_QA");
        std::env::set_var("RUST_SHOT_QA", "clipboard-test");
        let img = image::RgbaImage::new(1, 1);
        let copy = super::copy_image(&img, false);
        let protect = super::protect_formats();
        match prev {
            Some(v) => std::env::set_var("RUST_SHOT_QA", v),
            None => std::env::remove_var("RUST_SHOT_QA"),
        }
        assert!(copy.is_err());
        assert!(protect.is_err());
    }
}

pub fn copy_image(img: &RgbaImage, protect: bool) -> Result<(), String> {
    if qa_blocked() {
        return Err("clipboard disabled in QA".into());
    }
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

use crate::Region;
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
pub fn exclude(hwnd: HWND) -> bool {
    unsafe {
        let mut value = 0;
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) != 0
            && GetWindowDisplayAffinity(hwnd, &mut value) != 0
            && value == WDA_EXCLUDEFROMCAPTURE
    }
}
pub fn screen() -> Region {
    unsafe {
        Region {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}
pub fn monitors() -> Vec<Region> {
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, data: LPARAM) -> BOOL {
        (*(data as *mut Vec<Region>)).push(from_rect(*r));
        1
    }
    let mut result = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            std::ptr::null(),
            Some(add),
            &mut result as *mut _ as _,
        );
    }
    result
}
pub(super) fn from_rect(r: RECT) -> Region {
    Region {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    }
}
pub fn windows() -> Vec<(String, Region)> {
    unsafe extern "system" fn add(hwnd: HWND, data: LPARAM) -> BOOL {
        let mut rect = std::mem::zeroed();
        if IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 && GetWindowRect(hwnd, &mut rect) != 0
        {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != std::process::id() {
                let capacity = GetWindowTextLengthW(hwnd).clamp(0, 32767) + 1;
                let mut title = vec![0u16; capacity as usize];
                let len = GetWindowTextW(hwnd, title.as_mut_ptr(), capacity);
                if len == 0 {
                    return 1;
                }
                let r = from_rect(rect);
                if let Some(area) = r.intersection(screen()) {
                    (*(data as *mut Vec<(String, Region)>))
                        .push((String::from_utf16_lossy(&title[..len as usize]), area));
                }
            }
        }
        1
    }
    let mut list = vec![];
    unsafe {
        EnumWindows(Some(add), &mut list as *mut _ as _);
    }
    list
}

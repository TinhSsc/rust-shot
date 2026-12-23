use crate::Region;
use std::ptr::null_mut;
use std::sync::{OnceLock, RwLock};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::*,
    },
    UI::WindowsAndMessaging::*,
};
pub fn set_excluded(hwnd: HWND, excluded: bool) -> bool {
    let wanted = if excluded {
        WDA_EXCLUDEFROMCAPTURE
    } else {
        WDA_NONE
    };
    unsafe {
        let mut value = 0;
        SetWindowDisplayAffinity(hwnd, wanted) != 0
            && GetWindowDisplayAffinity(hwnd, &mut value) != 0
            && value == wanted
    }
}
pub fn exclude(hwnd: HWND) -> bool {
    set_excluded(hwnd, true)
}
#[derive(Clone)]
struct Displays {
    screen: Region,
    monitors: Vec<Region>,
}
fn collect() -> Displays {
    let screen = unsafe {
        Region {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    };
    let mut monitors = Vec::new();
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, data: LPARAM) -> BOOL {
        (*(data as *mut Vec<Region>)).push(from_rect(*r));
        1
    }
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            std::ptr::null(),
            Some(add),
            &mut monitors as *mut _ as _,
        );
    }
    Displays { screen, monitors }
}
fn displays() -> &'static RwLock<Displays> {
    static CACHE: OnceLock<RwLock<Displays>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(collect()))
}
pub fn screen() -> Region {
    displays()
        .read()
        .map(|d| d.screen)
        .unwrap_or_else(|e| e.into_inner().screen)
}
pub fn monitors() -> Vec<Region> {
    displays()
        .read()
        .map(|d| d.monitors.clone())
        .unwrap_or_else(|e| e.into_inner().monitors.clone())
}
pub fn invalidate_displays() {
    let fresh = collect();
    match displays().write() {
        Ok(mut d) => *d = fresh,
        Err(e) => *e.into_inner() = fresh,
    }
}
fn find_monitor(monitors: &[Region], x: i32, y: i32) -> Option<Region> {
    monitors
        .iter()
        .copied()
        .find(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
}
pub fn monitor_at_or_first(x: i32, y: i32) -> Option<Region> {
    match displays().read() {
        Ok(d) => find_monitor(&d.monitors, x, y).or_else(|| d.monitors.first().copied()),
        Err(e) => {
            let d = e.into_inner();
            find_monitor(&d.monitors, x, y).or_else(|| d.monitors.first().copied())
        }
    }
}
pub fn is_full_monitor(r: Region) -> bool {
    match displays().read() {
        Ok(d) => d.monitors.iter().any(|m| r.intersection(*m) == Some(*m)),
        Err(e) => e
            .into_inner()
            .monitors
            .iter()
            .any(|m| r.intersection(*m) == Some(*m)),
    }
}
pub(super) fn from_rect(r: RECT) -> Region {
    Region {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    }
}
struct Scan {
    bounds: Region,
    list: Vec<(u64, String, Region)>,
}
fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    let extended = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut rect as *mut _ as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
    };
    if extended < 0 || rect.right <= rect.left || rect.bottom <= rect.top {
        if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
            return None;
        }
    }
    (rect.right > rect.left && rect.bottom > rect.top).then_some(rect)
}
fn cloaked(hwnd: HWND) -> bool {
    let mut value = 0u32;
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut value as *mut _ as *mut _,
            std::mem::size_of::<u32>() as u32,
        )
    };
    hr >= 0 && value != 0
}
/// Visible top-level windows with their HWND identity and visible frame.
/// Skips hidden, minimized, cloaked, tool and own-process windows.
pub fn windows_detailed() -> Vec<(u64, String, Region)> {
    unsafe extern "system" fn add(hwnd: HWND, data: LPARAM) -> BOOL {
        let scan = &mut *(data as *mut Scan);
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || cloaked(hwnd) {
            return 1;
        }
        if (GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) != 0 {
            return 1;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == std::process::id() {
            return 1;
        }
        let Some(rect) = frame_bounds(hwnd) else {
            return 1;
        };
        let capacity = GetWindowTextLengthW(hwnd).clamp(0, 32767) + 1;
        let mut title = vec![0u16; capacity as usize];
        let len = GetWindowTextW(hwnd, title.as_mut_ptr(), capacity);
        if len == 0 {
            return 1;
        }
        if let Some(area) = from_rect(rect).intersection(scan.bounds) {
            scan.list.push((
                hwnd as u64,
                String::from_utf16_lossy(&title[..len as usize]),
                area,
            ));
        }
        1
    }
    let mut scan = Scan {
        bounds: screen(),
        list: vec![],
    };
    unsafe {
        EnumWindows(Some(add), &mut scan as *mut _ as _);
    }
    scan.list
}
pub fn windows() -> Vec<(String, Region)> {
    windows_detailed()
        .into_iter()
        .map(|(_, title, area)| (title, area))
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monitor_lookup_selects_containing_display_and_falls_back_to_first() {
        let monitors = [
            Region {
                x: -1920,
                y: 0,
                w: 1920,
                h: 1080,
            },
            Region {
                x: 0,
                y: 0,
                w: 2560,
                h: 1440,
            },
        ];
        assert_eq!(find_monitor(&monitors, -100, 10), Some(monitors[0]));
        assert_eq!(find_monitor(&monitors, 100, 10), Some(monitors[1]));
        assert_eq!(find_monitor(&monitors, 9999, 9999), None);
    }
    #[test]
    fn cached_displays_stay_stable_until_invalidated() {
        let a = monitors();
        assert_eq!(a, monitors());
        let s = screen();
        assert_eq!(s, screen());
        invalidate_displays();
        assert_eq!(a.len(), monitors().len());
    }
}

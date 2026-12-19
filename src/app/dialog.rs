use super::shell::Bus;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, Win32WindowHandle, WindowHandle, WindowsDisplayHandle,
};
use std::{
    num::NonZeroIsize,
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
};

static OPEN: AtomicBool = AtomicBool::new(false);

struct Parent(isize);

unsafe impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)))
        })
    }
}

unsafe impl HasDisplayHandle for Parent {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe {
            DisplayHandle::borrow_raw(RawDisplayHandle::Windows(WindowsDisplayHandle::new()))
        })
    }
}

fn set_topmost(hwnd: isize, on: bool) {
    unsafe {
        SetWindowPos(
            hwnd as _,
            if on { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Mở một native dialog. Trả `None` nếu đã có dialog khác đang mở (bỏ click lặp).
/// Khi có dialog, tạm thời bỏ topmost để dialog cha hiển thị phía trên NAV;
/// `Guard` khôi phục topmost và nhả khóa khi dialog đóng (kể cả khi hủy).
pub(super) fn dialog(bus: &Bus, always_on_top: bool) -> Option<(Guard, rfd::FileDialog)> {
    if OPEN
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return None;
    }
    if always_on_top {
        set_topmost(bus.hwnd, false);
    }
    let guard = Guard {
        hwnd: bus.hwnd,
        topmost: always_on_top,
    };
    let parent = Parent(bus.hwnd);
    Some((guard, rfd::FileDialog::new().set_parent(&parent)))
}

pub(super) struct Guard {
    hwnd: isize,
    topmost: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.topmost {
            set_topmost(self.hwnd, true);
        }
        OPEN.store(false, Ordering::Release);
    }
}

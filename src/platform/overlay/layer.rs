use super::Drag;
use crate::Region;
use eframe::egui;
use std::{cell::Cell, ptr::null_mut, sync::mpsc::Sender};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{
            Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
            Shell::DefSubclassProc,
            WindowsAndMessaging::*,
        },
    },
};
pub(super) struct Events {
    pub(super) tx: Sender<Drag>,
    pub(super) ctx: egui::Context,
}
pub(super) unsafe extern "system" fn mouse(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let x = lp as i16 as i32;
    let y = (lp >> 16) as i16 as i32;
    let event = match msg {
        WM_NCHITTEST => return HTCLIENT as isize,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
            return 1;
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            Drag::Start(x, y)
        }
        WM_MOUSEMOVE if wp & 1 != 0 => Drag::Move(x, y),
        WM_LBUTTONUP => {
            ReleaseCapture();
            Drag::End(x, y)
        }
        WM_RBUTTONDOWN => {
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            Drag::Cancel
        }
        WM_RBUTTONUP => return 0,
        WM_CONTEXTMENU => return 1,
        _ => return DefSubclassProc(hwnd, msg, wp, lp),
    };
    let events = &*(data as *const Events);
    let _ = events.tx.send(event);
    events.ctx.request_repaint();
    0
}

pub(super) struct Layer(
    pub(super) HWND,
    Cell<Option<(Region, isize)>>,
    Cell<Option<(Region, Region)>>,
);
impl Layer {
    pub(super) fn new() -> std::io::Result<Self> {
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                w!("STATIC"),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            Ok(Self(hwnd, Cell::new(None), Cell::new(None)))
        }
    }
    pub(super) fn show(&self, behind: HWND, screen: Region) {
        let key = (screen, behind as isize);
        if self.1.get() == Some(key) {
            return;
        }
        unsafe {
            SetWindowPos(
                self.0,
                behind,
                screen.x,
                screen.y,
                screen.w,
                screen.h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        self.1.set(Some(key));
    }
    pub(super) fn hide(&self) {
        if self.1.get().is_none() {
            return;
        }
        self.1.set(None);
        unsafe {
            ShowWindow(self.0, SW_HIDE);
        }
    }
    pub(super) fn difference(&self, outer: Region, inner: Region) {
        if self.2.get() == Some((outer, inner)) {
            return;
        }
        unsafe {
            let region = |r: Region| CreateRectRgn(r.x, r.y, r.x + r.w, r.y + r.h);
            let shape = region(outer);
            let hole = region(inner);
            CombineRgn(shape, shape, hole, RGN_DIFF);
            DeleteObject(hole);
            if SetWindowRgn(self.0, shape, 1) == 0 {
                DeleteObject(shape);
            } else {
                self.2.set(Some((outer, inner)));
            }
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

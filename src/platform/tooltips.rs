use eframe::egui::{self, Id, Rect};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    UI::{Controls::*, WindowsAndMessaging::*},
};
type Hints = Vec<(Rect, String)>;
fn key() -> Id {
    Id::new("toolbar.hints")
}
pub fn describe(ui: &egui::Ui, rect: Rect, text: &str) {
    let rect = rect.intersect(ui.clip_rect());
    if !rect.is_positive() {
        return;
    }
    ui.data_mut(|d| {
        d.get_temp_mut_or_default::<Hints>(key())
            .push((rect, text.to_owned()))
    });
}
pub struct Tooltips {
    hwnd: HWND,
    owner: HWND,
    items: Hints,
    scale: f32,
    animated: Option<bool>,
    safe: bool,
    strings: Vec<Vec<u16>>,
}
impl Tooltips {
    pub fn set_capture_excluded(&self, excluded: bool) {
        super::overlay::set_excluded(self.hwnd, excluded);
    }
    pub fn new(owner: HWND) -> Self {
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                TOOLTIPS_CLASSW,
                std::ptr::null(),
                WS_POPUP | TTS_ALWAYSTIP,
                0,
                0,
                0,
                0,
                owner,
                null_mut(),
                null_mut(),
                std::ptr::null(),
            )
        };
        let safe = super::overlay::exclude(hwnd);
        if !hwnd.is_null() {
            unsafe {
                SendMessageW(hwnd, TTM_SETDELAYTIME, TTDT_INITIAL as usize, 600);
                SendMessageW(hwnd, TTM_SETMAXTIPWIDTH, 0, 420);
            }
        }
        Self {
            owner,
            hwnd,
            items: vec![],
            scale: 0.,
            animated: None,
            safe,
            strings: vec![],
        }
    }
    pub fn dismiss(&self) {
        unsafe {
            SendMessageW(self.hwnd, TTM_POP, 0, 0);
        }
    }
    pub fn sync(&mut self, ctx: &egui::Context, animated: bool, suppress: bool) {
        let mut items = ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Hints>(key())));
        if suppress || !self.safe {
            items.clear();
        }
        if self.animated != Some(animated) && !self.hwnd.is_null() {
            self.animated = Some(animated);
            unsafe {
                let flags = (TTS_NOFADE | TTS_NOANIMATE) as i32;
                let style = GetWindowLongW(self.hwnd, GWL_STYLE);
                SetWindowLongW(
                    self.hwnd,
                    GWL_STYLE,
                    if animated {
                        style & !flags
                    } else {
                        style | flags
                    },
                );
            }
        }
        let s = ctx.pixels_per_point();
        if self.hwnd.is_null() || (items == self.items && self.scale == s) {
            return;
        }
        unsafe {
            let mut info = TTTOOLINFOW {
                cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
                hwnd: self.owner,
                uFlags: TTF_SUBCLASS,
                ..std::mem::zeroed()
            };
            for n in 0..self.items.len() {
                info.uId = n + 1;
                SendMessageW(self.hwnd, TTM_DELTOOLW, 0, &info as *const _ as isize);
            }
            self.strings.clear();
            for (n, (r, label)) in items.iter().enumerate() {
                self.strings
                    .push(label.encode_utf16().chain(Some(0)).collect());
                info.uId = n + 1;
                info.lpszText = self.strings[n].as_mut_ptr();
                info.rect = RECT {
                    left: (r.left() * s) as i32,
                    top: (r.top() * s) as i32,
                    right: (r.right() * s) as i32,
                    bottom: (r.bottom() * s) as i32,
                };
                SendMessageW(self.hwnd, TTM_ADDTOOLW, 0, &info as *const _ as isize);
            }
        }
        self.items = items;
        self.scale = s;
    }
}
#[cfg(test)]
pub fn hints(ctx: &egui::Context) -> Hints {
    ctx.data(|d| d.get_temp::<Hints>(key()).unwrap_or_default())
}
#[cfg(test)]
pub fn take_hints(ctx: &egui::Context) -> Hints {
    ctx.data_mut(|d| {
        let hints = d.get_temp::<Hints>(key()).unwrap_or_default();
        d.remove::<Hints>(key());
        hints
    })
}

impl Drop for Tooltips {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

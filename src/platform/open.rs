#[cfg(not(test))]
use windows_sys::Win32::UI::Shell::ShellExecuteW;
#[cfg(not(test))]
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[cfg(test)]
std::thread_local! {
    static OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub fn take_opened() -> Vec<String> {
    OPENED.with(|opened| std::mem::take(&mut *opened.borrow_mut()))
}

#[cfg(not(test))]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn uri(uri: &str) -> bool {
    #[cfg(test)]
    {
        OPENED.with(|opened| opened.borrow_mut().push(uri.to_owned()));
        true
    }
    #[cfg(not(test))]
    {
        let verb = wide("open");
        let target = wide(uri);
        let launched = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if launched as isize > 32 {
            return true;
        }
        std::process::Command::new("explorer.exe")
            .arg(uri)
            .spawn()
            .is_ok()
    }
}

pub fn settings_uri(detail: &str) -> &'static str {
    match detail {
        "Win + Shift + S" => "ms-settings:easeofaccess-keyboard",
        "Win + L" => "ms-settings:lockscreen",
        "Win + Tab" | "Alt + Tab" | "Alt + Esc" => "ms-settings:multitasking",
        "Win + Space" | "Win + ." | "Win + ," => "ms-settings:regionlanguage",
        "Win + S" | "Win + Q" => "ms-settings:search",
        _ => "ms-settings:",
    }
}

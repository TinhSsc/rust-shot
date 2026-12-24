fn reg_string(
    root: windows_sys::Win32::System::Registry::HKEY,
    sub: &str,
    name: &str,
) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, KEY_READ, REG_SZ,
    };
    let sub: Vec<u16> = sub.encode_utf16().chain(std::iter::once(0)).collect();
    let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut key = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return None;
        }
        let mut data = [0u16; 128];
        let mut len = (data.len() * 2) as u32;
        let mut kind = 0u32;
        let ok = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            data.as_mut_ptr() as *mut u8,
            &mut len,
        ) == 0
            && kind == REG_SZ;
        RegCloseKey(key);
        if !ok {
            return None;
        }
        let chars = (len as usize / 2).min(data.len());
        Some(
            String::from_utf16_lossy(&data[..chars])
                .trim_end_matches('\0')
                .to_owned(),
        )
    }
}

pub(super) fn windows_version() -> &'static str {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VERSION.get_or_init(|| {
        use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
        use windows_sys::Win32::System::SystemInformation::{GetVersionExW, OSVERSIONINFOW};
        if let Some(display) = reg_string(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "DisplayVersion",
        ) {
            if !display.is_empty() {
                return display;
            }
        }
        let mut info: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        if unsafe { GetVersionExW(&mut info) } == 0 {
            return "?".into();
        }
        format!(
            "{}.{} ({})",
            info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber
        )
    })
}

pub(super) fn data_path() -> String {
    crate::settings::preferences::config()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "?".into())
}

pub(super) fn diagnostics_text(version: &str, vi: bool) -> String {
    let t = crate::i18n::text(vi);
    format!(
        "rust-shot v{version}\n{}: {}\n{}: {}\n{}: {}",
        t.windows_version,
        windows_version(),
        t.architecture,
        std::env::consts::ARCH,
        t.data_path,
        data_path(),
    )
}

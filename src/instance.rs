use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, HWND},
    System::Threading::{
        CreateMutexW, OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GetPropW, GetWindowThreadProcessId, IsIconic, IsWindow, PostMessageW,
        SetPropW, ShowWindowAsync, SW_RESTORE, SW_SHOW, WM_APP,
    },
};

/// Window property stamped on the app's own top-level window so single-instance
/// lookup never depends on a hardcoded window title or class name.
const WINDOW_PROP: &str = "RustShot.Instance";

pub const ACTIVATE: u32 = WM_APP + 77;
pub const UPGRADE: u32 = WM_APP + 78;
const SYNCHRONIZE_ACCESS: u32 = 0x0010_0000;
const WAIT_OBJECT: u32 = 0;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Instance {
    pub pid: u32,
    pub exe: String,
    pub version: String,
    pub build: String,
    pub started: u64,
    pub mtime: u64,
    #[serde(default)]
    pub hwnd: Option<isize>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn file_mtime(path: &Path) -> u64 {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn path() -> Option<PathBuf> {
    crate::settings::preferences::config()
        .ok()
        .map(|dir| dir.join("instance.json"))
}

fn read_at(path: &Path) -> Option<Instance> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn mutex_name(qa: Option<&str>) -> String {
    match qa {
        None => "Local\\RustShot.Dynamic.2".to_string(),
        Some(id) => {
            let mut safe: String = id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .take(48)
                .collect();
            if safe.is_empty() {
                safe.push_str("isolated");
            }
            format!("Local\\RustShot.QA.{safe}")
        }
    }
}

pub fn current() -> Instance {
    let exe = std::env::current_exe().unwrap_or_default();
    Instance {
        pid: std::process::id(),
        exe: exe.to_string_lossy().into(),
        version: env!("CARGO_PKG_VERSION").into(),
        build: crate::logging::build_id().into(),
        started: now_ms(),
        mtime: file_mtime(&exe),
        hwnd: None,
    }
}

pub fn read() -> Option<Instance> {
    let info = read_at(&path()?)?;
    alive(info.pid).then_some(info)
}

pub fn write(info: &Instance) {
    if let Some(path) = path() {
        if let Ok(bytes) = serde_json::to_vec_pretty(info) {
            let _ = std::fs::write(path, bytes);
        }
    }
}

pub fn attach_hwnd(hwnd: isize) {
    stamp_window(hwnd as HWND);
    let Some(path) = path() else {
        return;
    };
    let Some(mut info) = read_at(&path) else {
        return;
    };
    if info.pid != std::process::id() {
        return;
    }
    info.hwnd = Some(hwnd);
    if let Ok(bytes) = serde_json::to_vec_pretty(&info) {
        let _ = std::fs::write(path, bytes);
    }
}

fn prop_name() -> Vec<u16> {
    WINDOW_PROP.encode_utf16().chain(Some(0)).collect()
}

fn stamp_window(hwnd: HWND) {
    let name = prop_name();
    unsafe {
        SetPropW(
            hwnd,
            name.as_ptr(),
            std::ptr::dangling_mut::<std::ffi::c_void>(),
        );
    }
}

fn is_stamped(hwnd: HWND) -> bool {
    let name = prop_name();
    unsafe { !GetPropW(hwnd, name.as_ptr()).is_null() }
}

pub fn clear(pid: u32) {
    if let Some(path) = path() {
        if read_at(&path).is_some_and(|info| info.pid == pid) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn semver(version: &str) -> (u64, u64, u64) {
    let mut parts = version.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn newer(current: &Instance, running: &Instance) -> bool {
    let mine = semver(&current.version);
    let theirs = semver(&running.version);
    if mine != theirs {
        return mine > theirs;
    }
    let known = |build: &str| !build.is_empty() && build != "dev";
    if known(&current.build) && known(&running.build) && current.build != running.build {
        return current.build > running.build;
    }
    current.mtime > running.mtime
}

pub fn alive(pid: u32) -> bool {
    unsafe {
        let process = OpenProcess(SYNCHRONIZE_ACCESS, 0, pid);
        if process.is_null() {
            return false;
        }
        let state = WaitForSingleObject(process, 0);
        CloseHandle(process);
        state != WAIT_OBJECT
    }
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

unsafe extern "system" fn each_window(hwnd: HWND, data: isize) -> i32 {
    if !is_stamped(hwnd) {
        return 1;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || !alive(pid) {
        return 1;
    }
    *(data as *mut Option<(HWND, u32)>) = Some((hwnd, pid));
    0
}

pub fn running() -> Option<(Instance, HWND)> {
    if crate::core::qa::active() {
        return None;
    }
    let cached = read();
    if let Some(info) = &cached {
        if let Some(hwnd) = info.hwnd {
            let hwnd = hwnd as HWND;
            if app_window(hwnd, info.pid) && same_executable(info.pid, &info.exe) {
                return Some((info.clone(), hwnd));
            }
        }
    }
    let mut found: Option<(HWND, u32)> = None;
    unsafe {
        EnumWindows(Some(each_window), &mut found as *mut _ as isize);
    }
    let (hwnd, pid) = found?;
    let exe = process_path(pid);
    let mut info = cached
        .filter(|info| info.pid == pid)
        .unwrap_or_else(|| Instance {
            pid,
            exe: exe.clone().unwrap_or_default(),
            version: "0.0.0".into(),
            build: "dev".into(),
            started: 0,
            mtime: exe
                .as_deref()
                .map(|e| file_mtime(Path::new(e)))
                .unwrap_or(0),
            hwnd: Some(hwnd as isize),
        });
    if let Some(exe) = exe {
        info.exe = exe;
    }
    Some((info, hwnd))
}

/// Shows a blocking error dialog when a second launch cannot find the window
/// of the running instance instead of exiting silently.
pub fn report_missing_window(message: &str) {
    let title: Vec<u16> = "Rust Shot".encode_utf16().chain(Some(0)).collect();
    let body: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
        );
    }
}

fn app_window(hwnd: HWND, pid: u32) -> bool {
    unsafe {
        if IsWindow(hwnd) == 0 {
            return false;
        }
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != pid || !alive(pid) {
            return false;
        }
        is_stamped(hwnd)
    }
}

/// True when the window belongs to a live process running the same executable
/// path as this process.
fn same_executable(pid: u32, expected: &str) -> bool {
    if expected.is_empty() {
        return true;
    }
    process_path(pid).is_some_and(|path| {
        std::path::Path::new(&path)
            .file_name()
            .zip(std::path::Path::new(expected).file_name())
            .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
    })
}

pub fn activate(hwnd: HWND) {
    unsafe {
        let cmd = if IsIconic(hwnd) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        ShowWindowAsync(hwnd, cmd);
        PostMessageW(hwnd, ACTIVATE, 0, 0);
    }
}

pub fn request_upgrade(hwnd: HWND) {
    unsafe {
        PostMessageW(hwnd, UPGRADE, 0, 0);
    }
}

pub fn close_window(hwnd: HWND) {
    unsafe {
        PostMessageW(
            hwnd,
            windows_sys::Win32::UI::WindowsAndMessaging::WM_CLOSE,
            0,
            0,
        );
    }
}

pub fn wait_exit(pid: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if !alive(pid) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn acquire() -> bool {
    let name = mutex_name(crate::core::qa::id().as_deref());
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    unsafe {
        SetLastError(0);
        let mutex = CreateMutexW(std::ptr::null(), 0, wide.as_ptr());
        if mutex.is_null() {
            return false;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            false
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(version: &str, build: &str, mtime: u64) -> Instance {
        Instance {
            pid: 1,
            exe: String::new(),
            version: version.into(),
            build: build.into(),
            started: 0,
            mtime,
            hwnd: None,
        }
    }

    #[test]
    fn qa_mutex_name_is_isolated_from_user_instance() {
        assert_eq!(mutex_name(None), "Local\\RustShot.Dynamic.2".to_string());
        let a = mutex_name(Some("qa-123"));
        let b = mutex_name(Some("qa-456"));
        assert_ne!(a, mutex_name(None));
        assert_ne!(a, b);
        assert_eq!(mutex_name(Some("qa 123/../x")), "Local\\RustShot.QA.qa123x");
        assert_eq!(mutex_name(Some("///")), "Local\\RustShot.QA.isolated");
    }

    #[test]
    fn higher_semver_wins() {
        assert!(newer(&at("0.4.0", "dev", 1), &at("0.3.9", "2026", 2)));
        assert!(!newer(&at("0.3.0", "2026", 2), &at("0.4.0", "2026", 1)));
    }

    #[test]
    fn build_id_breaks_semver_ties() {
        let newer_build = at("0.3.0", "2026-12-15-0145-009", 1);
        let older_build = at("0.3.0", "2026-12-15-0144-008", 9);
        assert!(newer(&newer_build, &older_build));
        assert!(!newer(&older_build, &newer_build));
    }

    #[test]
    fn dev_builds_fall_back_to_mtime() {
        let dev = at("0.3.0", "dev", 20);
        let other = at("0.3.0", "dev", 10);
        assert!(newer(&dev, &other));
        assert!(!newer(&other, &dev));
    }

    #[test]
    fn half_dev_pair_uses_mtime() {
        assert!(newer(&at("0.3.0", "2026", 30), &at("0.3.0", "dev", 20)));
        assert!(!newer(&at("0.3.0", "2026", 10), &at("0.3.0", "dev", 20)));
    }

    #[test]
    fn same_executable_accepts_matching_file_name_and_rejects_other_names() {
        let me = std::env::current_exe().unwrap();
        let name = me.to_string_lossy().into_owned();
        assert!(same_executable(std::process::id(), &name));
        assert!(!same_executable(
            std::process::id(),
            "C:/other/not-rust-shot.exe"
        ));
        assert!(same_executable(std::process::id(), ""));
    }

    #[test]
    fn app_window_requires_stamped_window_for_own_pid() {
        assert!(!app_window(std::ptr::null_mut(), std::process::id()));
    }
}

#[test]
fn attach_hwnd_ignores_other_pid_and_updates_own_instance_file() {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-inst-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let _env = crate::core::export::env_lock();
    let _cfg = crate::core::export::set_config_dir(&dir);
    let mut other = current();
    other.pid = other.pid.wrapping_add(1);
    write(&other);
    attach_hwnd(77);
    assert_eq!(read_at(&path().unwrap()).unwrap().hwnd, None);
    let mine = current();
    write(&mine);
    attach_hwnd(77);
    assert_eq!(read_at(&path().unwrap()).unwrap().hwnd, Some(77));
    assert!(!app_window(std::ptr::null_mut(), std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
}

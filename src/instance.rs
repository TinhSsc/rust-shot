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
        EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, PostMessageW,
        ShowWindowAsync, SW_SHOW, WM_APP,
    },
};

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

pub fn current() -> Instance {
    let exe = std::env::current_exe().unwrap_or_default();
    Instance {
        pid: std::process::id(),
        exe: exe.to_string_lossy().into(),
        version: env!("CARGO_PKG_VERSION").into(),
        build: crate::logging::build_id().into(),
        started: now_ms(),
        mtime: file_mtime(&exe),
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
    let mut class = [0u16; 64];
    let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    if n <= 0 || String::from_utf16_lossy(&class[..n as usize]) != "Window Class" {
        return 1;
    }
    let mut title = [0u16; 128];
    let t = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
    if t <= 0 || !String::from_utf16_lossy(&title[..t as usize]).starts_with("rust-shot") {
        return 1;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    *(data as *mut Option<(HWND, u32)>) = Some((hwnd, pid));
    0
}

pub fn running() -> Option<(Instance, HWND)> {
    let mut found: Option<(HWND, u32)> = None;
    unsafe {
        EnumWindows(Some(each_window), &mut found as *mut _ as isize);
    }
    let (hwnd, pid) = found?;
    let mut info = read().filter(|info| info.pid == pid).unwrap_or_else(|| {
        let exe = process_path(pid).unwrap_or_default();
        Instance {
            pid,
            exe: exe.clone(),
            version: "0.0.0".into(),
            build: "dev".into(),
            started: 0,
            mtime: file_mtime(Path::new(&exe)),
        }
    });
    if let Some(exe) = process_path(pid) {
        info.exe = exe;
    }
    Some((info, hwnd))
}

pub fn activate(hwnd: HWND) {
    unsafe {
        ShowWindowAsync(hwnd, SW_SHOW);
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
    unsafe {
        SetLastError(0);
        let mutex = CreateMutexW(
            std::ptr::null(),
            0,
            windows_sys::w!("Local\\RustShot.Dynamic.2"),
        );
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
        }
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
}

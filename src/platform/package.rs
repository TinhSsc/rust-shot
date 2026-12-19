pub use crate::core::update::{PackageIdentity, Version4};
fn parse_full_name(full: &str) -> Option<PackageIdentity> {
    let mut parts = full.split('_');
    let name = parts.next()?;
    let version = Version4::parse(parts.next()?)?;
    let architecture = parts.next()?.to_ascii_lowercase();
    if name.is_empty() || architecture.is_empty() {
        return None;
    }
    Some(PackageIdentity {
        name: name.to_owned(),
        version,
        architecture,
    })
}

#[cfg(not(test))]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentPackageFullName(
        package_full_name_length: *mut u32,
        package_full_name: *mut u16,
    ) -> i32;
}

pub fn current() -> Option<PackageIdentity> {
    #[cfg(test)]
    {
        None
    }
    #[cfg(not(test))]
    {
        static CACHE: std::sync::OnceLock<Option<PackageIdentity>> = std::sync::OnceLock::new();
        CACHE.get_or_init(read_current).clone()
    }
}

#[cfg(not(test))]
fn read_current() -> Option<PackageIdentity> {
    unsafe {
        let mut len = 0u32;
        let rc = GetCurrentPackageFullName(&mut len, std::ptr::null_mut());
        if rc != 122 || len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        let rc = GetCurrentPackageFullName(&mut len, buf.as_mut_ptr());
        if rc != 0 || len == 0 {
            return None;
        }
        let take = (len as usize).saturating_sub(1).min(buf.len());
        let full = String::from_utf16_lossy(&buf[..take]);
        parse_full_name(&full)
    }
}

pub fn is_packaged() -> bool {
    current().is_some()
}

#[cfg(not(test))]
fn task() -> Result<windows::ApplicationModel::StartupTask, String> {
    use windows::core::HSTRING;
    use windows::ApplicationModel::StartupTask;
    let id = HSTRING::from("RustShotStartup");
    StartupTask::GetAsync(&id)
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())
}

#[cfg(not(test))]
pub fn set_startup(on: bool) -> Result<bool, String> {
    use windows::ApplicationModel::StartupTaskState;
    let task = task()?;
    if on {
        let state = task
            .RequestEnableAsync()
            .map_err(|e| e.to_string())?
            .get()
            .map_err(|e| e.to_string())?;
        match state {
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => Ok(true),
            StartupTaskState::DisabledByUser => {
                Err("startup is disabled by the user in Windows settings".into())
            }
            StartupTaskState::DisabledByPolicy => Err("startup is disabled by policy".into()),
            _ => Err("Windows did not enable startup".into()),
        }
    } else {
        task.Disable().map_err(|e| e.to_string())?;
        Ok(false)
    }
}

#[cfg(test)]
pub fn set_startup(_on: bool) -> Result<bool, String> {
    Err("startup task is only available in packaged builds".into())
}

#[cfg(not(test))]
pub fn startup_state() -> Option<bool> {
    use windows::ApplicationModel::StartupTaskState;
    let task = task().ok()?;
    let state = task.State().ok()?;
    Some(matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    ))
}

#[cfg(test)]
pub fn startup_state() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_full_name_parses_identity_and_four_part_version() {
        let info = parse_full_name("TinhSsc.RustShot.Beta_0.3.0.12_x64__abcdef").unwrap();
        assert_eq!(info.name, "TinhSsc.RustShot.Beta");
        assert_eq!(info.version, Version4([0, 3, 0, 12]));
        assert_eq!(info.architecture, "x64");
        assert!(parse_full_name("bad").is_none());
        assert!(parse_full_name("Name_1.2.3_x64__x").is_none());
    }
}

#[cfg(test)]
pub(crate) static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
pub(crate) struct EnvGuard {
    prev: Option<std::ffi::OsString>,
}
#[cfg(test)]
impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var("RUST_SHOT_CONFIG", v),
            None => std::env::remove_var("RUST_SHOT_CONFIG"),
        }
    }
}
#[cfg(test)]
pub(crate) fn set_config_dir(dir: &std::path::Path) -> EnvGuard {
    let prev = std::env::var_os("RUST_SHOT_CONFIG");
    std::env::set_var("RUST_SHOT_CONFIG", dir);
    EnvGuard { prev }
}

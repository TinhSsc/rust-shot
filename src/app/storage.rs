use crate::Mode;
use directories::UserDirs;
use std::path::PathBuf;

pub use crate::core::session::{SessionFile, SessionRecord};

pub fn load_sessions() -> Vec<SessionRecord> {
    preferences::config()
        .ok()
        .and_then(|d| std::fs::read(d.join("sessions.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn write_sessions(list: &[SessionRecord]) -> std::io::Result<()> {
    preferences::write("sessions.json", &list)
}
pub fn folder(mode: Mode) -> PathBuf {
    let dirs = UserDirs::new();
    dirs.as_ref()
        .and_then(|d| {
            if mode == Mode::Photo {
                d.picture_dir()
            } else {
                d.video_dir()
            }
        })
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rust-shot")
}
use super::{preferences, Action, App, Command};
use crate::features::recording;
use std::{os::windows::process::CommandExt, path::Path, process::Command as Process};

/// Explorer needs `/select,<path>` as a single argument; passing the path
/// separately breaks paths with spaces or non-ASCII characters.
fn reveal_arg(path: &Path) -> String {
    format!("/select,{}", path.display())
}
fn remove_legacy_run() {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, HKEY_CURRENT_USER, KEY_SET_VALUE,
    };
    unsafe {
        let mut key = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            windows_sys::core::w!(r"Software\Microsoft\Windows\CurrentVersion\Run"),
            0,
            KEY_SET_VALUE,
            &mut key,
        ) == 0
        {
            RegDeleteValueW(key, windows_sys::core::w!("RustShot"));
            RegCloseKey(key);
        }
    }
}

pub fn startup(on: bool) -> Result<(), String> {
    if crate::core::qa::active() {
        return Err("startup disabled in QA".into());
    }
    if crate::platform::package::is_packaged() {
        let result = crate::platform::package::set_startup(on).map(|_| ());
        remove_legacy_run();
        return result;
    }
    let mut reg = Process::new("reg.exe");
    reg.creation_flags(0x08000000).args([
        if on { "add" } else { "delete" },
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "RustShot",
        "/f",
    ]);
    if on {
        reg.args(["/t", "REG_SZ", "/d"]).arg(format!(
            "\"{}\" --autostart",
            std::env::current_exe()
                .map_err(|e| e.to_string())?
                .display()
        ));
    }
    let out = reg.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into())
    }
}

pub fn migrate_packaged_startup(prefs: &mut crate::settings::preferences::Preferences) {
    if !crate::platform::package::is_packaged() {
        return;
    }
    remove_legacy_run();
    if !prefs.startup {
        return;
    }
    match crate::platform::package::startup_state() {
        Some(true) => {}
        state => {
            if let Err(error) = crate::platform::package::set_startup(true) {
                crate::logging::event("STARTUP", &error);
                if state.is_some() {
                    prefs.startup = false;
                }
            }
        }
    }
}
impl App {
    pub(super) fn remember_session(&mut self, session: &recording::SessionOutcome) {
        let record = SessionRecord {
            id: session.session_id.clone(),
            at: chrono::Local::now().format("%d/%m %H:%M").to_string(),
            files: session
                .outputs
                .iter()
                .map(|o| SessionFile {
                    name: o
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| o.output_id.clone()),
                    path: o.path.clone(),
                    ok: o.state == recording::BranchState::Saved,
                })
                .collect(),
        };
        self.bar.sessions.retain(|s| s.id != record.id);
        self.bar.sessions.insert(0, record);
        self.bar.sessions.truncate(40);
        if let Err(e) = write_sessions(&self.bar.sessions) {
            self.error(e.to_string());
        }
    }
    pub(super) fn remember(&mut self, path: &std::path::Path) {
        self.bar.history.retain(|p| p != path);
        self.bar.history.insert(0, path.into());
        self.bar.history.truncate(100);
        self.bar.last_saved = Some(path.into());
        self.write_history();
    }
    fn write_history(&mut self) {
        if let Err(e) = preferences::write("history.json", &self.bar.history) {
            self.error(e.to_string());
        }
    }
    pub(super) fn files(&mut self, c: Command) {
        let bus = self.shell.bus.clone();
        if matches!(
            c,
            Command::SaveAs(_) | Command::CopyImage(_) | Command::Copy(_)
        ) {
            if self.jobs.file_ops >= 4 {
                return self.error(
                    self.bar
                        .prefs
                        .tr("Dang x? ly t?p", "Busy processing files")
                        .into(),
                );
            }
            self.jobs.file_ops += 1;
        }
        let quality = self.bar.prefs.quality;
        let protect = self.bar.prefs.clipboard_protect;
        let always_on_top = self.bar.prefs.always_on_top;
        match c {
            Command::Pick(i) => Self::pick_dir(bus, i, always_on_top),
            Command::SaveAs(img) => Self::save_as(bus, img, quality, always_on_top),
            Command::CopyImage(img) => Self::copy_image(bus, img, protect),
            Command::Remove(path) => self.remove_file(path),
            Command::Forget(path) => self.forget_file(path),
            Command::Permanent(path) => self.permanent_file(path),
            Command::ClearHistory => {
                self.bar.history.clear();
                self.bar.confirm_clear = false;
                self.bar.last_saved = None;
                self.write_history();
            }
            Command::Copy(path) => Self::copy_path(bus, path),
            Command::Open(ref path) | Command::Reveal(ref path) => {
                self.open_path(matches!(c, Command::Reveal(_)), path)
            }
            _ => unreachable!(),
        }
    }

    fn drop_history_entry(&mut self, path: &std::path::Path) {
        self.bar.history.retain(|p| p != path);
        if self.bar.last_saved.as_deref() == Some(path) {
            self.bar.last_saved = self.bar.history.first().cloned();
        }
        self.write_history();
    }
    fn remove_file(&mut self, path: std::path::PathBuf) {
        self.bar.confirm = None;
        if !path.exists() {
            self.drop_history_entry(&path);
            return;
        }
        match crate::platform::recycle::trash(&path) {
            Ok(()) => {
                self.drop_history_entry(&path);
                self.bar.permanent = None;
            }
            Err(_) => {
                self.bar.permanent = Some(path);
            }
        }
    }
    fn forget_file(&mut self, path: std::path::PathBuf) {
        self.drop_history_entry(&path);
        self.bar.confirm = None;
        self.bar.permanent = None;
    }
    fn permanent_file(&mut self, path: std::path::PathBuf) {
        self.bar.permanent = None;
        if let Err(e) = crate::platform::recycle::permanent(&path) {
            self.error(e.to_string());
            return;
        }
        self.drop_history_entry(&path);
    }

    fn open_path(&mut self, reveal: bool, path: &std::path::PathBuf) {
        if self.bar.prefs.directories.contains(path) {
            if let Err(e) = std::fs::create_dir_all(path) {
                self.error(e.to_string());
                return;
            }
        }
        if !path.exists() {
            if reveal {
                if let Some(dir) = path.parent().filter(|d| d.is_dir()) {
                    let msg = self.bar.prefs.tr(
                        "Tệp đã bị di chuyển hoặc xóa. Đang mở thư mục chứa.",
                        "File was moved or deleted. Opening its folder.",
                    );
                    self.notice(msg.into(), path.display().to_string(), false, None, None);
                    if let Err(e) = Process::new("explorer.exe").arg(dir).spawn() {
                        crate::logging::event("EXPLORER", &e.to_string());
                    }
                } else {
                    let msg = self
                        .bar
                        .prefs
                        .tr("Không còn đường dẫn hợp lệ", "No valid path remains");
                    self.notice(msg.into(), String::new(), false, None, None);
                }
            } else {
                self.error(format!(
                    "{} · {}",
                    self.bar.prefs.tr("Không tìm thấy", "Missing"),
                    path.display()
                ));
            }
            return;
        }
        self.bar.selecting = false;
        let mut proc = Process::new("explorer.exe");
        if reveal {
            proc.arg(reveal_arg(path));
        } else {
            proc.arg(path);
        }
        if let Err(e) = proc.spawn() {
            crate::logging::event("EXPLORER", &e.to_string());
        }
    }

    fn pick_dir(bus: super::shell::Bus, i: usize, always_on_top: bool) {
        let Some((guard, dialog)) = super::dialog::dialog(&bus, always_on_top) else {
            return;
        };
        std::thread::spawn(move || {
            let _guard = guard;
            if let Some(dir) = dialog.pick_folder() {
                bus.send(Action::Directory(i, dir))
            }
        });
    }

    fn save_as(
        bus: super::shell::Bus,
        img: std::sync::Arc<image::RgbaImage>,
        quality: u8,
        always_on_top: bool,
    ) {
        let Some((guard, dialog)) = super::dialog::dialog(&bus, always_on_top) else {
            bus.send(Action::Saved(None));
            return;
        };
        std::thread::spawn(move || {
            let _guard = guard;
            if let Some(path) = dialog
                .set_file_name("rust-shot.png")
                .add_filter("Image", &["png", "jpg", "webp"])
                .save_file()
            {
                bus.send(Action::Saved(Some(crate::features::capture::save_quality(
                    &img, &path, quality,
                ))))
            } else {
                bus.send(Action::Saved(None))
            }
        });
    }

    fn copy_image(bus: super::shell::Bus, img: std::sync::Arc<image::RgbaImage>, protect: bool) {
        std::thread::spawn(move || {
            bus.send(Action::Copied(crate::features::capture::copy_with(
                &img, protect,
            )))
        });
    }

    fn copy_path(bus: super::shell::Bus, path: std::path::PathBuf) {
        std::thread::spawn(move || {
            let result = if crate::core::qa::active() {
                Err("clipboard disabled in QA".to_string())
            } else if path.extension().is_some_and(|e| e == "mp4") {
                arboard::Clipboard::new()
                    .and_then(|mut c| c.set().file_list(&[path]))
                    .map_err(|e| e.to_string())
            } else {
                image::open(path)
                    .map_err(|e| e.to_string())
                    .and_then(|img| crate::features::capture::copy(&img.to_rgba8()))
            };
            bus.send(Action::Copied(result));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::reveal_arg;
    use std::path::Path;

    #[test]
    fn reveal_arg_keeps_path_in_single_argument_with_spaces() {
        let arg = reveal_arg(Path::new(r"C:\My Photos\ảnh đẹp 01.png"));
        assert_eq!(arg, r"/select,C:\My Photos\ảnh đẹp 01.png");
    }

    #[test]
    fn reveal_arg_does_not_split_path_into_separate_arguments() {
        let arg = reveal_arg(Path::new("D:\\clip 001.mp4"));
        assert!(!arg.contains("\" \""));
        assert!(arg.starts_with("/select,"));
        assert_eq!(arg.matches("/select,").count(), 1);
    }
}

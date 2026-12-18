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
use std::{os::windows::process::CommandExt, process::Command as Process};
pub fn startup(on: bool) -> Result<(), String> {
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
        match c {
            Command::Pick(i) => Self::pick_dir(bus, i),
            Command::SaveAs(img) => Self::save_as(bus, img),
            Command::CopyImage(img) => Self::copy_image(bus, img),
            Command::Remove(path) => self.remove_file(path),
            Command::Copy(path) => Self::copy_path(bus, path),
            Command::Open(ref path) | Command::Reveal(ref path) => {
                self.open_path(matches!(c, Command::Reveal(_)), path)
            }
            _ => unreachable!(),
        }
    }

    fn remove_file(&mut self, path: std::path::PathBuf) {
        if path.exists() {
            if let Err(e) = std::fs::remove_file(&path) {
                self.error(e.to_string());
                return;
            }
        }
        self.bar.history.retain(|p| *p != path);
        self.bar.confirm = None;
        self.write_history();
    }

    fn open_path(&mut self, reveal: bool, path: &std::path::PathBuf) {
        if self.bar.prefs.directories.contains(path) {
            if let Err(e) = std::fs::create_dir_all(path) {
                self.error(e.to_string());
                return;
            }
        }
        if !path.exists() {
            self.error(format!(
                "{} · {}",
                self.bar.prefs.tr("Không tìm thấy", "Missing"),
                path.display()
            ));
            return;
        }
        self.bar.selecting = false;
        let mut proc = Process::new("explorer.exe");
        if reveal {
            proc.arg("/select,");
        }
        if let Err(e) = proc.arg(path).spawn() {
            self.error(e.to_string());
        }
    }

    fn pick_dir(bus: super::shell::Bus, i: usize) {
        std::thread::spawn(move || {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                bus.send(Action::Directory(i, dir))
            }
        });
    }

    fn save_as(bus: super::shell::Bus, img: std::sync::Arc<image::RgbaImage>) {
        std::thread::spawn(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("rust-shot.png")
                .add_filter("Image", &["png", "jpg", "webp"])
                .save_file()
            {
                bus.send(Action::Saved(Some(crate::features::capture::save(
                    &img, &path,
                ))))
            } else {
                bus.send(Action::Saved(None))
            }
        });
    }

    fn copy_image(bus: super::shell::Bus, img: std::sync::Arc<image::RgbaImage>) {
        std::thread::spawn(move || bus.send(Action::Copied(crate::features::capture::copy(&img))));
    }

    fn copy_path(bus: super::shell::Bus, path: std::path::PathBuf) {
        std::thread::spawn(move || {
            let result = if path.extension().is_some_and(|e| e == "mp4") {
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

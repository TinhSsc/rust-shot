use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

const MAX_BYTES: u64 = 1024 * 1024;
const ROTATIONS: usize = 3;

struct Logger {
    dir: PathBuf,
    file: Option<File>,
    #[allow(dead_code)]
    bytes: u64,
}

static LOG: Mutex<Option<Logger>> = Mutex::new(None);

pub fn build_id() -> &'static str {
    option_env!("RUST_SHOT_BUILD_ID")
        .filter(|s| !s.is_empty())
        .unwrap_or("dev")
}

fn lock() -> MutexGuard<'static, Option<Logger>> {
    LOG.lock().unwrap_or_else(|e| e.into_inner())
}

fn stamp() -> String {
    chrono::Local::now()
        .format("%Y-%m-%dT%H:%M:%S%.3f")
        .to_string()
}

pub fn sanitize(detail: &str) -> String {
    let mut out = String::new();
    for token in detail.split_whitespace() {
        let redacted = token.contains(":\\")
            || token.contains("\\\\")
            || token.starts_with("\\\\")
            || (token.contains('/') && token.len() > 8);
        out.push_str(if redacted { "<path>" } else { token });
        out.push(' ');
    }
    let out = out.trim_end();
    if out.chars().count() > 200 {
        out.chars().take(200).collect()
    } else {
        out.to_owned()
    }
}

impl Logger {
    fn rotate_if(&mut self, limit: u64) {
        let current = self.dir.join("runtime.log");
        if fs::metadata(&current).map(|m| m.len()).unwrap_or(0) < limit {
            return;
        }
        let _ = fs::remove_file(self.dir.join(format!("runtime.{ROTATIONS}.log")));
        for i in (1..ROTATIONS).rev() {
            let from = self.dir.join(format!("runtime.{i}.log"));
            let to = self.dir.join(format!("runtime.{}.log", i + 1));
            if from.exists() {
                let _ = fs::rename(from, to);
            }
        }
        if current.exists() {
            let _ = fs::rename(&current, self.dir.join("runtime.1.log"));
        }
        self.file = None;
        self.bytes = 0;
    }

    fn write(&mut self, line: &str) {
        self.rotate_if(MAX_BYTES);
        if self.file.is_none() {
            match OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.dir.join("runtime.log"))
            {
                Ok(file) => self.file = Some(file),
                Err(_) => return,
            }
        }
        if let Some(file) = &mut self.file {
            if writeln!(file, "{line}").is_ok() {
                self.bytes += line.len() as u64 + 1;
            }
            let _ = file.flush();
        }
    }
}

fn line(event: &str, detail: &str) -> String {
    format!(
        "{} pid={} build={} {} | {}",
        stamp(),
        std::process::id(),
        build_id(),
        event,
        detail
    )
}

pub fn event(event: &str, detail: &str) {
    let line = line(event, &sanitize(detail));
    if let Some(log) = lock().as_mut() {
        log.write(&line);
    }
}

pub fn path_event(event: &str, path: &Path) {
    let line = line(event, &path.to_string_lossy());
    if let Some(log) = lock().as_mut() {
        log.write(&line);
    }
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("panic");
        event("PANIC", message);
        previous(info);
    }));
}

fn base_dir(exe: &Path) -> PathBuf {
    let mut root = exe.parent().unwrap_or(Path::new("."));
    for _ in 0..8 {
        if root.join("Cargo.toml").is_file() {
            return root.to_path_buf();
        }
        match root.parent() {
            Some(parent) => root = parent,
            None => break,
        }
    }
    exe.parent().unwrap_or(Path::new(".")).to_path_buf()
}

pub fn init() {
    let dir = std::env::var_os("RUST_SHOT_LOG_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            let exe = std::env::current_exe().ok()?;
            Some(base_dir(&exe).join("logs").join("runtime"))
        })
        .unwrap_or_else(|| PathBuf::from("logs/runtime"));
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    *lock() = Some(Logger {
        dir,
        file: None,
        bytes: 0,
    });
    install_panic_hook();
    event(
        "START",
        &format!(
            "version={} pid={}",
            env!("CARGO_PKG_VERSION"),
            std::process::id()
        ),
    );
    if let Ok(exe) = std::env::current_exe() {
        path_event("EXE", &exe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_removes_paths_and_caps_length() {
        let clean = sanitize("cannot open C:\\Users\\me\\secret.png for \\\\server\\share");
        assert!(!clean.contains("Users"));
        assert!(!clean.contains("secret"));
        assert!(clean.contains("<path>"));
        assert!(sanitize(&"x".repeat(500)).chars().count() <= 200);
    }

    #[test]
    fn rotation_keeps_three_files() {
        let dir = std::env::temp_dir().join(format!("rust-shot-log-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut log = Logger {
            dir: dir.clone(),
            file: None,
            bytes: 0,
        };
        for _ in 0..4 {
            log.rotate_if(5);
            log.write("0123456789");
        }
        for name in [
            "runtime.log",
            "runtime.1.log",
            "runtime.2.log",
            "runtime.3.log",
        ] {
            assert!(dir.join(name).exists(), "missing {name}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn init_writes_start_line_and_events() {
        let dir = std::env::temp_dir().join(format!("rust-shot-log-init-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        std::env::set_var("RUST_SHOT_LOG_DIR", &dir);
        init();
        event("PROBE", "ok");
        std::env::remove_var("RUST_SHOT_LOG_DIR");
        let text = fs::read_to_string(dir.join("runtime.log")).unwrap();
        assert!(text.contains("START"), "{text}");
        assert!(text.contains("PROBE | ok"), "{text}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn base_dir_finds_project_root() {
        let root = std::env::temp_dir().join(format!("rust-shot-root-{}", std::process::id()));
        let nested = root.join("dist").join("latest");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("Cargo.toml"), "").unwrap();
        assert_eq!(base_dir(&nested.join("rust-shot.exe")), root);
        fs::remove_dir_all(&root).unwrap();
    }
}

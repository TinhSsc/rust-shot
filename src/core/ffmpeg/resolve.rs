use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Custom,
    Packaged,
    Installed,
    Path,
}

/// Where the active FFmpeg + FFprobe pair came from.
#[derive(Clone, Debug)]
pub struct Info {
    pub source: Source,
    pub dir: PathBuf,
}

#[derive(Clone)]
pub struct Pair {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

pub(super) fn hidden(cmd: Command) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = cmd;
    cmd.creation_flags(0x08000000);
    cmd
}

const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);

fn output_with_timeout(cmd: &mut Command) -> Option<std::process::Output> {
    use std::io::Read;
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take();
    let mut err = child.stderr.take();
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(s) = out.as_mut() {
            let _ = s.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(s) = err.as_mut() {
            let _ = s.read_to_end(&mut buf);
        }
        buf
    });
    let deadline = std::time::Instant::now() + PROBE_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
    let status = child.wait().ok()?;
    Some(std::process::Output {
        status,
        stdout: out_thread.join().unwrap_or_default(),
        stderr: err_thread.join().unwrap_or_default(),
    })
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

fn config_dir() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RUST_SHOT_CONFIG") {
        return Some(PathBuf::from(path));
    }
    directories::BaseDirs::new().map(|d| d.config_dir().join("rust-shot"))
}

pub(super) fn installed_dir() -> Option<PathBuf> {
    config_dir().map(|d| d.join("ffmpeg").join(super::VERSION))
}

fn packaged_dir() -> Option<PathBuf> {
    exe_dir().map(|d| d.join("ffmpeg"))
}

pub(super) fn pair_in(dir: &Path) -> Option<Pair> {
    let ffmpeg = dir.join("ffmpeg.exe");
    let ffprobe = dir.join("ffprobe.exe");
    (ffmpeg.is_file() && ffprobe.is_file()).then_some(Pair { ffmpeg, ffprobe })
}

fn on_path() -> Option<Pair> {
    let find = |name: &str| -> Option<PathBuf> {
        let mut cmd = hidden(Command::new("where"));
        cmd.arg(name);
        let out = output_with_timeout(&mut cmd)?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let first = text.lines().map(str::trim).find(|l| !l.is_empty())?;
        let path = PathBuf::from(first);
        path.is_file().then_some(path)
    };
    let ffmpeg = find("ffmpeg.exe")?;
    let ffprobe = find("ffprobe.exe")?;
    Some(Pair { ffmpeg, ffprobe })
}

fn runs(path: &Path) -> bool {
    let mut cmd = hidden(Command::new(path));
    cmd.arg("-version");
    output_with_timeout(&mut cmd).is_some_and(|out| out.status.success())
}

fn encoders(ffmpeg: &Path) -> Option<String> {
    let mut cmd = hidden(Command::new(ffmpeg));
    cmd.args(["-hide_banner", "-encoders"]);
    let out = output_with_timeout(&mut cmd)?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn encode_probe(ffmpeg: &Path) -> bool {
    let mut cmd = hidden(Command::new(ffmpeg));
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-f",
        "lavfi",
        "-i",
        "color=c=black:s=96x54:r=30:d=0.1",
        "-an",
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-f",
        "null",
        "-",
    ]);
    output_with_timeout(&mut cmd).is_some_and(|out| out.status.success())
}

pub(super) fn compatible(pair: &Pair) -> bool {
    if !runs(&pair.ffmpeg) || !runs(&pair.ffprobe) {
        return false;
    }
    let Some(list) = encoders(&pair.ffmpeg) else {
        return false;
    };
    ["libx264", "libvpx-vp9", "aac", "libopus"]
        .iter()
        .all(|name| list.contains(name))
        && encode_probe(&pair.ffmpeg)
}

/// Resolves a user-supplied path: either the directory holding the pair or
/// the ffmpeg.exe itself. Returns the pair only when both binaries verify.
pub(super) fn pair_from_input(input: &Path) -> Option<Pair> {
    let dir = if input.is_file() {
        input.parent()?.to_path_buf()
    } else {
        input.to_path_buf()
    };
    let pair = pair_in(&dir)?;
    compatible(&pair).then_some(pair)
}

pub(super) fn resolve(custom: Option<&Path>) -> Option<(Pair, Source)> {
    if let Some(dir) = custom {
        if let Some(pair) = pair_from_input(dir) {
            return Some((pair, Source::Custom));
        }
    }
    if let Some(dir) = packaged_dir() {
        if let Some(pair) = pair_in(&dir) {
            if compatible(&pair) {
                return Some((pair, Source::Packaged));
            }
        }
    }
    if let Some(dir) = installed_dir() {
        if let Some(pair) = pair_in(&dir) {
            if compatible(&pair) {
                return Some((pair, Source::Installed));
            }
        }
    }
    if let Some(pair) = on_path() {
        if compatible(&pair) {
            return Some((pair, Source::Path));
        }
    }
    None
}

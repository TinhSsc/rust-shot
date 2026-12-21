use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Custom,
    Packaged,
    Installed,
    Path,
}

/// A verified FFmpeg + FFprobe pair and where it came from.
#[derive(Clone, Debug)]
pub struct Info {
    pub source: Source,
    pub dir: PathBuf,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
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
        let out = hidden(Command::new("where")).arg(name).output().ok()?;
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
    hidden(Command::new(path))
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn encoders(ffmpeg: &Path) -> Option<String> {
    let out = hidden(Command::new(ffmpeg))
        .args(["-hide_banner", "-encoders"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn encode_probe(ffmpeg: &Path) -> bool {
    hidden(Command::new(ffmpeg))
        .args([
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
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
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

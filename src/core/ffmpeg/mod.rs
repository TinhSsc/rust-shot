//! Single entry point for the bundled / self-installed FFmpeg + FFprobe pair.
//!
//! Order: packaged next to the exe -> self-installed under the app config dir
//! -> PATH -> download. Every consumer goes through `acquire()` so the pair is
//! never replaced while a job is running.

mod install;
mod resolve;
mod state;
#[cfg(test)]
mod tests;

pub use resolve::{Info, Source};
pub use state::{
    acquire, cancel, clear_custom, custom_path, ffmpeg, ffprobe, info, prepare, ready, reinstall,
    remove_installed, selftest, set_custom, shutdown, state, Error, Guard, State,
};

pub const VERSION: &str = "9.0.2";
pub const URL: &str =
    "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.0.2-essentials_build.zip";
pub const SHA256: &str = "60f467265b1e312373dbcd92200c2618a74850f98d3d078e94296bb3fa2047ba";
pub const SIZE: u64 = 114_768_076;
pub const ARCHIVE_ROOT: &str = "ffmpeg-9.0.2-essentials_build";
pub const LICENSE: &str = "GPL-3.0-or-later";
pub const SOURCE_URL: &str = "https://github.com/FFmpeg/FFmpeg/commit/946fcce07b";
pub const SOURCE_ARCHIVE: &str = "https://github.com/FFmpeg/FFmpeg/archive/946fcce07b.tar.gz";

use super::resolve::{self, Pair};
use super::state::{self, Error, State};
use super::{ARCHIVE_ROOT, LICENSE, SHA256, SIZE, SOURCE_ARCHIVE, SOURCE_URL, URL, VERSION};
use crate::core::net::{self, HttpError};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const CONNECT_TIMEOUT_MS: i32 = 15_000;
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const RETRIES: u32 = 3;
const UNPACK_FILES: usize = 4;

pub(super) fn install(cancel: &AtomicBool) -> Result<Pair, Error> {
    let dir = resolve::installed_dir().ok_or(Error::Io)?;
    let parent = dir.parent().ok_or(Error::Io)?;
    fs::create_dir_all(parent).map_err(|_| Error::Io)?;
    let part = parent.join(format!("ffmpeg-{VERSION}.zip.part"));
    let zip = parent.join(format!("ffmpeg-{VERSION}.zip"));
    let mut last = Error::Network;
    for attempt in 0..RETRIES {
        if cancel.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        match fetch(&zip, &part, cancel) {
            Ok(()) => {
                // The archive is downloaded and checksum-verified. Extraction
                // failures are reported as-is instead of re-downloading the
                // same archive three times.
                return unpack(&zip, &dir);
            }
            Err(e) => {
                let stop = matches!(e, Error::Cancelled | Error::Checksum);
                last = e;
                if stop {
                    break;
                }
            }
        }
        if attempt + 1 < RETRIES {
            std::thread::sleep(Duration::from_secs(2 + attempt as u64 * 3));
        }
    }
    Err(last)
}

fn fetch(zip: &Path, part: &Path, cancel: &AtomicBool) -> Result<(), Error> {
    // A complete, verified archive is kept between attempts so a failed
    // extraction can be retried without downloading again.
    if zip.is_file() {
        if fs::metadata(zip).map(|m| m.len()).unwrap_or(0) == SIZE
            && sha256_file(zip).ok().as_deref() == Some(SHA256)
        {
            state::set_state(State::Installing {
                files_done: 0,
                files_total: UNPACK_FILES,
            });
            return Ok(());
        }
        let _ = fs::remove_file(zip);
    }
    let part_len = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    let resume = resume_offset(part_len);
    if resume == 0 && part_len > 0 {
        let _ = fs::remove_file(part);
    }
    let mut resumed = resume > 0;
    if resumed {
        state::set_state(State::Downloading {
            done: resume,
            total: Some(SIZE),
            resumed: true,
        });
    }
    let mut last = 0u64;
    let result = net::download_to_file_resumable(
        URL,
        part,
        resume,
        CONNECT_TIMEOUT_MS,
        TOTAL_TIMEOUT,
        &mut |done, total| {
            let restarted = done < last;
            let previous = last;
            last = done;
            if restarted {
                resumed = false;
            }
            if restarted || done == 0 || done >= previous + 256 * 1024 || total == Some(done) {
                state::set_state(State::Downloading {
                    done,
                    total: total.or(Some(SIZE)),
                    resumed,
                });
            }
        },
        cancel,
    );
    if let Err(e) = result {
        // Keep the partial file so the next launch or "Try again" resumes.
        return Err(map_http(e));
    }
    state::set_state(State::Verifying);
    let hash = sha256_file(part).map_err(|_| Error::Io)?;
    if hash != SHA256 {
        let _ = fs::remove_file(part);
        return Err(Error::Checksum);
    }
    fs::rename(part, zip).map_err(|_| Error::Io)?;
    state::set_state(State::Installing {
        files_done: 0,
        files_total: UNPACK_FILES,
    });
    Ok(())
}

/// Only a strictly partial file is worth resuming; a full-sized `.part` must
/// be verified from scratch (Range starting at SIZE would get HTTP 416).
pub(super) fn resume_offset(part_len: u64) -> u64 {
    if part_len > 0 && part_len < SIZE {
        part_len
    } else {
        0
    }
}

/// Bytes already saved on disk that the next attempt can reuse.
pub(super) fn pending_download() -> Option<u64> {
    let dir = resolve::installed_dir()?;
    let parent = dir.parent()?;
    let zip = parent.join(format!("ffmpeg-{VERSION}.zip"));
    if zip.is_file()
        && fs::metadata(&zip).ok().map(|m| m.len()) == Some(SIZE)
        && sha256_file(&zip).ok().as_deref() == Some(SHA256)
    {
        return Some(SIZE);
    }
    let part = parent.join(format!("ffmpeg-{VERSION}.zip.part"));
    let len = fs::metadata(&part).ok().map(|m| m.len()).unwrap_or(0);
    (len > 0 && len < SIZE).then_some(len)
}

fn map_http(e: HttpError) -> Error {
    match e {
        HttpError::Cancelled => Error::Cancelled,
        HttpError::Timeout => Error::Timeout,
        HttpError::TooLarge => Error::TooLarge,
        HttpError::Io => Error::Io,
        _ => Error::Network,
    }
}

pub(super) fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let out = hasher.finalize();
    Ok(out.iter().map(|b| format!("{b:02x}")).collect())
}

fn unpack(zip: &Path, dir: &Path) -> Result<Pair, Error> {
    let parent = dir.parent().ok_or(Error::Io)?;
    fs::create_dir_all(parent).map_err(|_| Error::Io)?;
    let stage = parent.join(format!(".stage-{}", std::process::id()));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|_| Error::Io)?;
    let mut files_done = 0usize;
    let result = extract_into(zip, &stage, &mut |done| {
        files_done = done;
        state::set_state(State::Installing {
            files_done: done,
            files_total: UNPACK_FILES,
        });
    })
    .and_then(|()| {
        let pair = resolve::pair_in(&stage).ok_or(Error::Archive)?;
        if !resolve::compatible(&pair) {
            return Err(Error::Incompatible);
        }
        if dir.exists() {
            fs::remove_dir_all(dir).map_err(|_| Error::Io)?;
        }
        fs::rename(&stage, dir).map_err(|_| Error::Io)?;
        resolve::pair_in(dir).ok_or(Error::Archive)
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

fn extract_into(zip: &Path, stage: &Path, progress: &mut dyn FnMut(usize)) -> Result<(), Error> {
    let file = File::open(zip).map_err(|_| Error::Io)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| Error::Archive)?;
    let wanted = [
        ("bin/ffmpeg.exe", "ffmpeg.exe"),
        ("bin/ffprobe.exe", "ffprobe.exe"),
        ("LICENSE", "LICENSE.txt"),
        ("README.txt", "README.txt"),
    ];
    for (i, (rel, name)) in wanted.iter().enumerate() {
        let entry = format!("{ARCHIVE_ROOT}/{rel}");
        let mut zf = archive.by_name(&entry).map_err(|_| Error::Archive)?;
        if zf.enclosed_name().is_none() {
            return Err(Error::Archive);
        }
        let mut out = File::create(stage.join(name)).map_err(|_| Error::Io)?;
        io::copy(&mut zf, &mut out).map_err(|_| Error::Io)?;
        progress(i + 1);
    }
    let source = format!(
        "FFmpeg {VERSION}\nLicense: {LICENSE}\nSource: {SOURCE_URL}\nSource archive: {SOURCE_ARCHIVE}\nVendor: gyan.dev\nArchive SHA-256: {SHA256}\n"
    );
    let mut f = File::create(stage.join("SOURCE.txt")).map_err(|_| Error::Io)?;
    f.write_all(source.as_bytes()).map_err(|_| Error::Io)?;
    fs::write(stage.join(".installed"), SHA256).map_err(|_| Error::Io)?;
    Ok(())
}

/// Deletes the copy Rust Shot installed itself (never touches packaged, PATH or custom copies).
pub(super) fn remove_installed() -> Result<(), Error> {
    let Some(dir) = resolve::installed_dir() else {
        return Ok(());
    };
    let Some(parent) = dir.parent() else {
        return Ok(());
    };
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|_| Error::Io)?;
    }
    let zip = parent.join(format!("ffmpeg-{VERSION}.zip"));
    let part = parent.join(format!("ffmpeg-{VERSION}.zip.part"));
    let _ = fs::remove_file(zip);
    let _ = fs::remove_file(part);
    Ok(())
}

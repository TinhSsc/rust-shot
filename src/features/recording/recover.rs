use std::path::Path;

pub(crate) fn valid_mp4(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let len = f.metadata().map_or(0, |m| m.len());
    let mut at = 0;
    let mut movie = false;
    let mut data = false;
    while at + 8 <= len {
        let mut h = [0; 8];
        if f.seek(SeekFrom::Start(at)).is_err() || f.read_exact(&mut h).is_err() {
            return false;
        }
        let mut size = u32::from_be_bytes(h[..4].try_into().unwrap()) as u64;
        if size == 1 {
            let mut bytes = [0; 8];
            if f.read_exact(&mut bytes).is_err() {
                return false;
            }
            size = u64::from_be_bytes(bytes);
        }
        if size < 8 || size > len - at {
            return false;
        }
        movie |= &h[4..] == b"moov" && size > 16;
        data |= &h[4..] == b"mdat" && size > 8;
        at += size;
    }
    movie && data && at == len
}

pub(crate) fn verify_video(path: &Path, ext: &str) -> bool {
    if !super::multi::valid_container(path, ext) {
        return false;
    }
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        return false;
    };
    let probe = guard
        .probe_command()
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output();
    match probe {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            text.trim().parse::<f64>().is_ok_and(|d| d > 0.0)
        }
        Ok(_) => false,
        Err(_) => true,
    }
}

pub fn verify_decode(path: &Path) -> bool {
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        return true;
    };
    match guard
        .command()
        .args(["-nostdin", "-v", "error", "-xerror", "-threads", "1", "-i"])
        .arg(path)
        .args(["-map", "0:v:0", "-frames:v", "1", "-f", "null", "-"])
        .output()
    {
        Ok(o) => o.status.success(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(_) => false,
    }
}

pub fn recover(source: &Path, dest: &Path) -> bool {
    if !source.is_file() || dest.exists() {
        return false;
    }
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        return false;
    };
    guard
        .command()
        .args(["-nostdin", "-n", "-loglevel", "error", "-f", "mov", "-i"])
        .arg(source)
        .args(["-map", "0:v:0", "-c", "copy", "-f", "mp4"])
        .arg(dest)
        .status()
        .is_ok_and(|s| s.success())
        && valid_mp4(dest)
}

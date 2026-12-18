use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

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

pub fn recover(source: &Path, dest: &Path) -> bool {
    if !source.is_file() || dest.exists() {
        return false;
    }
    Command::new("ffmpeg.exe")
        .creation_flags(0x08000000)
        .args(["-nostdin", "-n", "-loglevel", "error", "-f", "mov", "-i"])
        .arg(source)
        .args(["-map", "0:v:0", "-c", "copy", "-f", "mp4"])
        .arg(dest)
        .status()
        .is_ok_and(|s| s.success())
        && valid_mp4(dest)
}

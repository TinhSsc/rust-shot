use std::path::{Path, PathBuf};

pub fn publish(temp: &Path, wanted: &Path) -> Result<PathBuf, String> {
    if !temp.is_file() {
        return Err("missing temp file".into());
    }
    let mut target = wanted.to_path_buf();
    if target.exists() {
        let stem = wanted
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "output".into());
        let ext = wanted
            .extension()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "mp4".into());
        let dir = wanted.parent().unwrap_or(Path::new("."));
        let mut n = 1;
        loop {
            let candidate = dir.join(format!("{stem}-{n}.{ext}"));
            if !candidate.exists() {
                target = candidate;
                break;
            }
            n += 1;
            if n > 999 {
                return Err("no free file name".into());
            }
        }
    }
    std::fs::rename(temp, &target).map_err(|e| e.to_string())?;
    Ok(target)
}

pub fn valid_container(path: &Path, ext: &str) -> bool {
    if std::fs::metadata(path)
        .map(|m| m.len() < 64)
        .unwrap_or(true)
    {
        return false;
    }
    if ext == "mp4" {
        return super::super::valid_mp4(path);
    }
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && head == [0x1A, 0x45, 0xDF, 0xA3]
}

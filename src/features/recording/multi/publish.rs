use std::path::{Path, PathBuf};

fn candidates(wanted: &Path) -> impl Iterator<Item = PathBuf> {
    let stem = wanted
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let ext = wanted
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "mp4".into());
    let dir = wanted.parent().unwrap_or(Path::new(".")).to_path_buf();
    std::iter::once(wanted.to_path_buf())
        .chain((2..=9999).map(move |n| dir.join(format!("{stem}-{n}.{ext}"))))
}

pub fn publish(temp: &Path, wanted: &Path) -> Result<PathBuf, String> {
    if !temp.is_file() {
        return Err("missing temp file".into());
    }
    let dir = wanted.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for candidate in candidates(wanted) {
        if candidate.exists() {
            continue;
        }
        let part = candidate.with_file_name(format!(
            ".{}.part-{}-{}",
            candidate
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "out".into()),
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        if std::fs::copy(temp, &part).is_err() {
            continue;
        }
        if let Ok(file) = std::fs::File::open(&part) {
            let _ = file.sync_all();
        }
        let published = std::fs::hard_link(&part, &candidate).is_ok();
        let _ = std::fs::remove_file(&part);
        if published {
            let _ = std::fs::remove_file(temp);
            return Ok(candidate);
        }
    }
    Err("no free file name".into())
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
        && if ext == "gif" {
            head == *b"GIF8"
        } else {
            head == [0x1A, 0x45, 0xDF, 0xA3]
        }
}

use super::*;
use std::path::{Path, PathBuf};

pub fn file_stem(
    template: &str,
    prefix: &str,
    session: &str,
    suffix: &str,
    index: usize,
    name: &str,
) -> String {
    let tpl = if template.trim().is_empty() {
        "{session}-{suffix}"
    } else {
        template.trim()
    };
    let has_suffix = tpl.contains("{suffix}");
    let mut stem = tpl
        .replace("{prefix}", prefix.trim())
        .replace("{session}", session)
        .replace("{suffix}", suffix.trim())
        .replace("{index}", &(index + 1).to_string())
        .replace("{name}", name)
        .replace(".{ext}", "")
        .replace("{ext}", "");
    if validate::reserved(stem.trim().trim_matches(['-', '_', ' ', '.'])) {
        stem.insert_str(0, "file-");
    }
    let has_ext = tpl.contains("{ext}");
    if !has_suffix && has_ext && !suffix.trim().is_empty() {
        let clean = suffix.trim().trim_start_matches(['-', '_', ' ']);
        if !stem.to_lowercase().ends_with(&clean.to_lowercase()) {
            stem = format!("{stem}-{clean}");
        }
    }
    let cleaned: String = stem
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let mut out = cleaned.trim().trim_matches(['-', '_', ' ', '.']).to_owned();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    while out.contains(" -") || out.contains("- ") {
        out = out.replace(" -", "-").replace("- ", "-");
    }
    out = out.trim_matches(['-', '_', ' ', '.']).to_owned();
    if out.is_empty() {
        out = format!(
            "{session}-{}",
            if suffix.is_empty() { name } else { suffix }
        );
    }
    if validate::reserved(&out) {
        out.insert_str(0, "file-");
    }
    out.chars().take(120).collect()
}

pub(super) fn unique_stem(
    dir: &Path,
    stem: &str,
    ext: &str,
    used: &mut std::collections::BTreeSet<String>,
) -> String {
    let mut candidate = stem.to_owned();
    let mut n = 1;
    loop {
        let key = format!("{}-{candidate}.{ext}", dir.display()).to_lowercase();
        let exists = dir.join(format!("{candidate}.{ext}")).exists();
        if !exists && used.insert(key) {
            return candidate;
        }
        candidate = format!("{stem}-{n}");
        n += 1;
        if n > 999 {
            return candidate;
        }
    }
}

pub(super) fn temp_path(
    final_path: &Path,
    used: &mut std::collections::BTreeSet<String>,
) -> PathBuf {
    let dir = final_path.parent().unwrap_or(Path::new("."));
    let stem = final_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let ext = final_path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "mp4".into());
    let mut candidate = dir.join(format!(".{stem}.part.{ext}"));
    let mut n = 1;
    while candidate.exists() || !used.insert(candidate.display().to_string().to_lowercase()) {
        candidate = dir.join(format!(".{stem}.part{n}.{ext}"));
        n += 1;
    }
    candidate
}

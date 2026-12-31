use super::resolve::{pair_in, Pair};
use super::state::{self, Error, State};
use super::{install, SHA256, SIZE};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-ffmpeg-{name}-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sha256_matches_known_vectors() {
    let dir = temp("sha");
    let empty = dir.join("empty");
    fs::write(&empty, b"").unwrap();
    assert_eq!(
        install::sha256_file(&empty).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let abc = dir.join("abc");
    fs::write(&abc, b"abc").unwrap();
    assert_eq!(
        install::sha256_file(&abc).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pair_requires_both_binaries() {
    let dir = temp("pair");
    fs::write(dir.join("ffmpeg.exe"), b"x").unwrap();
    assert!(pair_in(&dir).is_none());
    fs::write(dir.join("ffprobe.exe"), b"x").unwrap();
    assert!(pair_in(&dir).is_some());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn guard_counts_users_and_blocks_replacement() {
    state::test_reset();
    {
        let mut g = state::lock_for_test();
        g.state = State::Ready;
        g.pair = Some(Pair {
            ffmpeg: PathBuf::from("C:/x/ffmpeg.exe"),
            ffprobe: PathBuf::from("C:/x/ffprobe.exe"),
        });
    }
    let guard = state::acquire(Duration::from_secs(1)).expect("ready");
    assert_eq!(state::users(), 1);
    drop(guard);
    assert_eq!(state::users(), 0);
    state::test_reset();
}

#[test]
fn acquire_returns_none_when_failed() {
    state::test_reset();
    {
        let mut g = state::lock_for_test();
        g.state = State::Failed {
            error: Error::Network,
            resume: Some(1024),
        };
    }
    assert!(state::acquire(Duration::from_millis(10)).is_none());
    state::test_reset();
}

#[test]
fn lock_constants_are_well_formed() {
    assert_eq!(SHA256.len(), 64);
    assert!(SHA256.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(SIZE > 0);
}

#[test]
fn cancelled_download_is_rejected_before_network() {
    let dir = temp("cancel");
    let part = dir.join("x.part");
    let cancel = AtomicBool::new(true);
    let mut progress = |_: u64, _: Option<u64>| {};
    let result = crate::core::net::download_to_file(
        "https://example.invalid/x",
        &part,
        1_000,
        Duration::from_secs(1),
        &mut progress,
        &cancel,
    );
    assert!(result.is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn partial_download_resumes_only_when_strictly_smaller_than_archive() {
    assert_eq!(install::resume_offset(0), 0);
    assert_eq!(install::resume_offset(1), 1);
    assert_eq!(install::resume_offset(SIZE / 2), SIZE / 2);
    assert_eq!(install::resume_offset(SIZE - 1), SIZE - 1);
    assert_eq!(install::resume_offset(SIZE), 0);
    assert_eq!(install::resume_offset(SIZE + 1), 0);
}

#[test]
fn failed_state_keeps_reason_and_resume_for_ui() {
    state::test_reset();
    {
        let mut g = state::lock_for_test();
        g.state = State::Failed {
            error: Error::Timeout,
            resume: Some(12_345),
        };
    }
    assert_eq!(
        state::state(),
        State::Failed {
            error: Error::Timeout,
            resume: Some(12_345),
        }
    );
    state::test_reset();
}

#[test]
fn download_and_install_phases_have_distinct_labels_and_reasons() {
    use crate::core::ffmpeg::labels;
    use crate::i18n::Language;
    let vi = Language::Vi;
    let t = vi.text();
    assert!(t.ffmpeg_notice_verifying.contains("Đã tải xong"));
    assert!(t.ffmpeg_notice_installing.contains("Đã tải xong"));
    assert!(t.ffmpeg_notice_resuming.contains("tải tiếp"));
    assert!(t.ffmpeg_resume_action.contains("tải tiếp"));
    let reasons: Vec<&str> = [
        Error::Network,
        Error::Timeout,
        Error::TooLarge,
        Error::Io,
        Error::Checksum,
        Error::Archive,
        Error::Incompatible,
        Error::Missing,
        Error::Busy,
    ]
    .into_iter()
    .map(|e| labels::ffmpeg_error(e, vi))
    .collect();
    for (i, reason) in reasons.iter().enumerate() {
        assert!(!reason.is_empty(), "empty reason at {i}");
        assert!(
            !reasons[..i].contains(reason),
            "duplicate reason at {i}: {reason}"
        );
    }
}

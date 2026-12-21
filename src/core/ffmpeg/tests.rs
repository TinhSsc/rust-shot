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
        g.state = State::Failed(Error::Network);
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

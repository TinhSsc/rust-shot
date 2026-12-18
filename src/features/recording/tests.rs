use super::*;
use std::process::Command;
use std::thread;
use std::time::Duration;
#[test]
#[ignore = "requires ffmpeg and ffprobe on PATH"]
fn finalize_synthetic_video() {
    let path = std::env::temp_dir().join(format!(
        "rust-shot-{}-{}.mp4",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    let ctl = Control::default();
    let c = ctl.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        thread::sleep(Duration::from_millis(450));
        c.toggle();
        let pause = c.snapshot().elapsed;
        thread::sleep(Duration::from_millis(600));
        assert_eq!(pause, c.snapshot().elapsed);
        c.toggle();
        thread::sleep(Duration::from_millis(450));
        c.toggle();
        thread::sleep(Duration::from_millis(200));
        c.stop();
    });
    let mut frames = 0;
    encode(
        Region {
            x: 0,
            y: 0,
            w: 320,
            h: 240,
        },
        &path,
        ctl.clone(),
        &Settings::default(),
        crate::i18n::Language::Vi.text(),
        |frame| {
            if frames == 0 {
                tx.send(()).unwrap();
            }
            frames += 1;
            frame
                .pixels()
                .fill(if frames < 10 { 0xffdd4444 } else { 0xff336699 });
            true
        },
    )
    .unwrap();
    worker.join().unwrap();
    let output = Command::new("ffprobe.exe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-show_entries",
            "stream=codec_name,width,height,avg_frame_rate,nb_read_frames",
            "-of",
            "csv=p=0",
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let info = String::from_utf8_lossy(&output.stdout);
    let count = info
        .trim()
        .strip_prefix("h264,320,240,30/1,")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert_eq!(
        count,
        (ctl.snapshot().elapsed.as_secs_f64() * 30.).ceil() as u64
    );
    assert!(frames > 10);
    let recovered = path.with_extension("recovered.mp4");
    assert!(recover(&path, &recovered));
    assert!(!recover(&path, &recovered));
    assert!(!recover(&path, &path));
    assert!(valid_mp4(&path));
    println!(
        "{} frames at 30 fps, 800 ms paused · {}",
        count,
        path.display()
    );
}

use super::{encoder::VideoEncoder, feed::Feed, pump, recover::valid_mp4, Control};
use crate::{i18n::Text, platform::bitmap::Bitmap, settings::Settings, Region};
use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Stdio},
    sync::Arc,
    thread,
};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct EncodeStats {
    pub frames: u64,
    pub dropped: u64,
    pub skipped: u64,
}

pub(super) fn encode(
    r: Region,
    path: &Path,
    control: Control,
    settings: &Settings,
    t: &Text,
    grab: impl FnMut(&mut Bitmap) -> bool,
) -> Result<String, String> {
    encode_stats(r, path, control, settings, t, grab).0
}

pub(super) fn encode_stats(
    r: Region,
    path: &Path,
    control: Control,
    settings: &Settings,
    t: &Text,
    mut grab: impl FnMut(&mut Bitmap) -> bool,
) -> (Result<String, String>, EncodeStats) {
    if let Err(e) = ensure_space(path) {
        return (Err(e), EncodeStats::default());
    }
    let fps = settings.fps.max(1);
    let encoder = super::encoder::select(r.w as u32, r.h as u32, fps);
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        return (Err(t.ffmpeg_fail.to_owned()), EncodeStats::default());
    };
    let mut child = match spawn_encoder(&guard, r, path, settings, t, fps, encoder) {
        Ok(child) => child,
        Err(e) => return (Err(e), EncodeStats::default()),
    };
    let stderr = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        BufReader::new(stderr)
            .lines()
            .map_while(Result::ok)
            .last()
            .unwrap_or_default()
    });
    let pipe = child.stdin.take().unwrap();
    let feed = Arc::new(Feed::new());
    let writer_feed = feed.clone();
    let writer_control = control.clone();
    let writer = thread::spawn(move || pump::writer(writer_feed, writer_control, pipe, child, fps));
    let mut frame = match Bitmap::new(r.w, r.h) {
        Ok(frame) => frame,
        Err(e) => {
            control.stop();
            feed.close();
            let _ = writer.join();
            let _ = std::fs::remove_file(path);
            return (Err(e.to_string()), EncodeStats::default());
        }
    };
    let mut skipped = 0u64;
    let grab_failed = pump::produce(&control, fps, &feed, &mut frame, &mut grab, &mut skipped);
    if grab_failed {
        control.stop();
    }
    feed.close();
    let (written, failed, status) = match writer.join() {
        Ok(result) => result,
        Err(_) => {
            let _ = std::fs::remove_file(path);
            return (Err(t.interrupted.into()), EncodeStats::default());
        }
    };
    let error = errors.join().unwrap_or_default();
    let stats = EncodeStats {
        frames: written,
        dropped: feed.dropped(),
        skipped,
    };
    crate::logging::event(
        "RECORD",
        &format!(
            "encoder={} frames={} dropped={} skipped={}",
            encoder.name(),
            stats.frames,
            stats.dropped,
            stats.skipped
        ),
    );
    let failed = failed || grab_failed;
    let result = finish(path, written, failed, status, error, t);
    (result, stats)
}

fn finish(
    path: &Path,
    written: u64,
    failed: bool,
    status: Result<bool, String>,
    error: String,
    t: &Text,
) -> Result<String, String> {
    if written == 0 && !failed {
        let _ = std::fs::remove_file(path);
        return Ok(CANCELLED.into());
    }
    match status {
        Err(e) if e.is_empty() => Err(t.timeout.into()),
        Err(e) => Err(e),
        Ok(true) if !failed && written > 0 && valid_mp4(path) && super::verify_decode(path) => {
            Ok(t.recorded.into())
        }
        _ => {
            let _ = std::fs::remove_file(path);
            Err(format!(
                "{} · {}",
                t.interrupted,
                if error.is_empty() {
                    t.capture_fail
                } else {
                    &error
                }
            ))
        }
    }
}

pub const CANCELLED: &str = "cancelled";

fn ensure_space(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let dir: Vec<u16> = path
        .parent()
        .unwrap()
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut free = 0;
    if unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            dir.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } != 0
        && free < 16 * 1024 * 1024
    {
        return Err(std::io::Error::from_raw_os_error(112).to_string());
    }
    Ok(())
}

fn spawn_encoder(
    guard: &crate::core::ffmpeg::Guard,
    r: Region,
    path: &Path,
    settings: &Settings,
    t: &Text,
    fps: u32,
    encoder: VideoEncoder,
) -> Result<Child, String> {
    let mut args = vec![
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-nostdin".to_owned(),
        "-n".to_owned(),
        "-f".to_owned(),
        "rawvideo".to_owned(),
        "-pixel_format".to_owned(),
        "bgra".to_owned(),
        "-video_size".to_owned(),
        format!("{}x{}", r.w, r.h),
        "-framerate".to_owned(),
        fps.to_string(),
        "-i".to_owned(),
        "pipe:0".to_owned(),
        "-an".to_owned(),
        "-c:v".to_owned(),
        encoder.name().to_owned(),
    ];
    if let Some((key, value)) = encoder.preset() {
        args.extend(["-".to_owned() + key, value.to_owned()]);
    }
    if encoder == VideoEncoder::Nvenc {
        args.extend(["-rc".to_owned(), "vbr".to_owned()]);
    }
    args.extend([
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-b:v".to_owned(),
        format!("{}k", settings.bitrate_kbps),
        "-g".to_owned(),
        (fps * 2).to_string(),
        "-movflags".to_owned(),
        "+frag_keyframe+empty_moov+default_base_moof".to_owned(),
    ]);
    let child = guard
        .command()
        .args(&args)
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} · {e}", t.ffmpeg_fail))?;
    Ok(child)
}

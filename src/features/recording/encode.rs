use super::{recover::valid_mp4, Control};
use crate::{i18n::Text, platform::bitmap::Bitmap, settings::Settings, Region};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(super) fn encode(
    r: Region,
    path: &Path,
    control: Control,
    settings: &Settings,
    t: &Text,
    mut grab: impl FnMut(&mut Bitmap) -> bool,
) -> Result<String, String> {
    ensure_space(path)?;
    let mut frame = Bitmap::new(r.w, r.h).map_err(|e| e.to_string())?;
    let fps = settings.fps;
    let mut child = spawn_encoder(r, path, settings, t, fps)?;
    let stderr = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        BufReader::new(stderr)
            .lines()
            .map_while(Result::ok)
            .last()
            .unwrap_or_default()
    });
    let mut pipe = child.stdin.take().unwrap();
    let monitor = spawn_monitor(child, control.clone());
    let (written, failed) = pump_frames(&control, fps, &mut pipe, &mut frame, &mut grab);
    control.stop();
    drop(pipe);
    let status = monitor.join().map_err(|_| t.interrupted)?;
    let error = errors.join().unwrap_or_default();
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
    r: Region,
    path: &Path,
    settings: &Settings,
    t: &Text,
    fps: u32,
) -> Result<Child, String> {
    let child = Command::new("ffmpeg.exe")
        .creation_flags(0x08000000)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-n",
            "-f",
            "rawvideo",
            "-pixel_format",
            "bgra",
            "-video_size",
            &format!("{}x{}", r.w, r.h),
            "-framerate",
            &fps.to_string(),
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-pix_fmt",
            "yuv420p",
            "-b:v",
            &format!("{}k", settings.bitrate_kbps),
            "-g",
            &(fps * 2).to_string(),
            "-movflags",
            "+frag_keyframe+empty_moov+default_base_moof",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} · {e}", t.ffmpeg_fail))?;
    Ok(child)
}

fn spawn_monitor(mut child: Child, control: Control) -> thread::JoinHandle<Result<bool, String>> {
    let ctl = control;
    thread::spawn(move || {
        let mut stop_at = None;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    ctl.stop();
                    return Ok(status.success());
                }
                Err(e) => {
                    ctl.stop();
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e.to_string());
                }
                _ => {}
            }
            if ctl.snapshot().stopped
                && stop_at.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(15)
            {
                let _ = child.kill();
                let _ = child.wait();
                return Err(String::new());
            }
            thread::sleep(Duration::from_millis(40));
        }
    })
}

fn pump_frames(
    control: &Control,
    fps: u32,
    pipe: &mut impl Write,
    frame: &mut Bitmap,
    grab: &mut impl FnMut(&mut Bitmap) -> bool,
) -> (u64, bool) {
    control.begin();
    let mut written = 0u64;
    let mut failed = false;
    loop {
        let state = control.snapshot();
        let due = (state.elapsed.as_secs_f64() * fps as f64).ceil() as u64;
        if state.stopped && written >= due {
            break;
        }
        if written >= due || (state.paused && written == 0 && !state.stopped) {
            thread::sleep(Duration::from_millis(if state.paused { 24 } else { 4 }));
            continue;
        }
        if state.stopped && written == 0 {
            break;
        }
        if !state.stopped && !state.paused && !grab(frame) {
            failed = true;
            break;
        }
        while written < due {
            if pipe.write_all(frame.bytes()).is_err() {
                failed = true;
                break;
            }
            if written == 0 {
                control.mark_ready();
            }
            written += 1;
        }
        if failed {
            break;
        }
    }
    (written, failed)
}

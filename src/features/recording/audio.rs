use super::Control;
pub use crate::platform::audio::{
    apply_volume, list_devices, peak_of, silence_bytes, silence_frames_needed, wav_header,
    AudioDevice, AudioTest, Meter, Source, TestState, TEST_MAX_SECS,
};
use crate::platform::audio::{
    open_device, write_silence, BYTES_PER_FRAME, SILENCE_TOLERANCE_FRAMES,
};
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use wasapi::{AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode};
pub struct Track {
    pub path: PathBuf,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<u64>>,
}

impl Track {
    pub fn stop(mut self) -> u64 {
        self.stop.store(true, Ordering::SeqCst);
        self.handle
            .take()
            .map(|h| h.join().unwrap_or(0))
            .unwrap_or(0)
    }
}

pub fn start(
    source: Source,
    device_id: Option<&str>,
    volume: u8,
    path: &Path,
    meter: Meter,
    control: Control,
    resume: bool,
) -> Result<Track, String> {
    let _ = wasapi::initialize_mta();
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
    let path = path.to_path_buf();
    let thread_path = path.clone();
    let device_id = device_id.map(str::to_owned);
    let stop_thread = stop.clone();
    let handle = thread::Builder::new()
        .name(format!("audio-{:?}", source))
        .spawn(move || {
            let result = run_capture(
                source,
                device_id.as_deref(),
                volume,
                &thread_path,
                resume,
                &stop_thread,
                &meter,
                &control,
                &tx,
            );
            if let Err(e) = result {
                crate::logging::event("AUDIO", &format!("capture failed: {e}"));
                let _ = tx.send(Err(e));
            }
            std::fs::metadata(&thread_path)
                .map(|m| m.len())
                .unwrap_or(0)
        })
        .map_err(|e| e.to_string())?;
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Err(e)) => {
            stop.store(true, Ordering::SeqCst);
            let _ = handle.join();
            Err(e)
        }
        Ok(Ok(())) => Ok(Track {
            path,
            stop,
            handle: Some(handle),
        }),
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            let _ = handle.join();
            Err("audio capture did not start".into())
        }
    }
}

fn resume_frames(bytes: u64) -> std::io::Result<u64> {
    bytes
        .checked_sub(44)
        .filter(|n| n.is_multiple_of(BYTES_PER_FRAME as u64))
        .map(|n| n / BYTES_PER_FRAME as u64)
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidData))
}

#[allow(clippy::too_many_arguments)]
fn run_capture(
    source: Source,
    device_id: Option<&str>,
    volume: u8,
    path: &Path,
    resume: bool,
    stop: &AtomicBool,
    meter: &Meter,
    control: &Control,
    ready: &std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let _ = wasapi::initialize_mta();
    let direction = match source {
        Source::Mic => Direction::Capture,
        Source::System => Direction::Render,
    };
    let enumerator = DeviceEnumerator::new().map_err(|e| e.to_string())?;
    let device = open_device(&enumerator, direction, device_id)?;
    let mut client: AudioClient = device.get_iaudioclient().map_err(|e| e.to_string())?;
    let format = WaveFormat::new(
        32,
        32,
        SampleType::Float,
        SAMPLE_RATE as usize,
        CHANNELS as usize,
        None,
    );
    let (default_period, _min_period) = client.get_device_period().map_err(|e| e.to_string())?;
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: default_period,
    };
    client
        .initialize_client(&format, Direction::Capture, mode, None)
        .map_err(|e| e.to_string())?;
    let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
    let capture = client.get_audiocaptureclient().map_err(|e| e.to_string())?;
    let (mut file, mut written_frames) = if resume {
        let file = std::fs::OpenOptions::new()
            .append(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        let frames = file
            .metadata()
            .and_then(|m| resume_frames(m.len()))
            .map_err(|e| e.to_string())?;
        (file, frames)
    } else {
        let mut file = File::create(path).map_err(|e| e.to_string())?;
        file.write_all(&wav_header(0)).map_err(|e| e.to_string())?;
        (file, 0)
    };
    let _ = ready.send(Ok(()));
    // Wait until the first video frame is written so audio starts with the picture.
    let deadline = Instant::now() + Duration::from_secs(10);
    while !control.ready() {
        if stop.load(Ordering::SeqCst) || Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    // A source enabled mid-recording starts with silence up to the shared clock.
    let lead = silence_frames_needed(written_frames, control.snapshot().elapsed);
    if lead > 0 {
        write_silence(&mut file, lead).map_err(|e| e.to_string())?;
        written_frames += lead;
    }
    client.start_stream().map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; BYTES_PER_FRAME * 4800];
    include!("audio_run_capture_1_body.rsinc");
    let _ = client.stop_stream();
    let tail = silence_frames_needed(written_frames, control.snapshot().elapsed);
    if tail > 0 {
        write_silence(&mut file, tail).map_err(|e| e.to_string())?;
        written_frames += tail;
    }
    let data_bytes = written_frames * BYTES_PER_FRAME as u64;
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(&wav_header(data_bytes))
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn drain(capture: &wasapi::AudioCaptureClient, buf: &mut [u8]) {
    if let Ok(Some(pending)) = capture.get_next_packet_size() {
        let frames = (pending as usize).min(buf.len() / BYTES_PER_FRAME);
        if frames > 0 {
            let _ = capture.read_from_device(&mut buf[..frames * BYTES_PER_FRAME]);
        }
    }
}

pub struct Config {
    pub mic: bool,
    pub system: bool,
    pub mic_device: Option<String>,
    pub system_device: Option<String>,
    pub mic_volume: u8,
    pub system_volume: u8,
    pub split: bool,
    pub session: String,
    pub dir: PathBuf,
}

impl Config {
    #[cfg(test)]
    pub fn active(&self) -> bool {
        self.mic || self.system
    }
    pub fn from_settings(s: &crate::settings::Settings, session: &str, dir: &Path) -> Self {
        Self {
            mic: s.mic,
            system: s.system_audio,
            mic_device: s.mic_device.clone(),
            system_device: s.system_device.clone(),
            mic_volume: s.mic_volume,
            system_volume: s.system_volume,
            split: s.split_track,
            session: session.to_owned(),
            dir: dir.to_path_buf(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn mux_args(
    video: &Path,
    tracks: &[PathBuf],
    container: crate::core::export::Container,
    kbps: u32,
    mono: bool,
    split: bool,
    out: &Path,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-nostdin".into(),
        "-y".into(),
        "-i".into(),
        video.display().to_string(),
    ];
    for t in tracks {
        args.push("-i".into());
        args.push(t.display().to_string());
    }
    let multi_split = tracks.len() > 1 && split;
    if multi_split {
        args.extend(["-map".into(), "0:v:0".into()]);
        for i in 1..=tracks.len() {
            args.push("-map".into());
            args.push(format!("{i}:a"));
        }
    } else {
        let filter = if tracks.len() > 1 {
            let inputs: String = (1..=tracks.len())
                .map(|i| format!("[{i}:a]"))
                .collect::<Vec<_>>()
                .join("");
            format!(
                "{inputs}amix=inputs={}:duration=longest:normalize=0[a]",
                tracks.len()
            )
        } else {
            "[1:a]apad[a]".to_string()
        };
        args.extend(["-filter_complex".into(), filter]);
        args.extend(["-map".into(), "0:v:0".into(), "-map".into(), "[a]".into()]);
    }
    args.extend(["-c:v".into(), "copy".into()]);
    args.extend(["-c:a".into(), container.audio_codec().into()]);
    args.extend(["-b:a".into(), format!("{}k", kbps.max(32))]);
    if mono {
        args.extend(["-ac".into(), "1".into()]);
    }
    if !multi_split {
        args.extend(["-shortest".into()]);
    }
    args.push(out.display().to_string());
    args
}

pub fn mux(
    video: &Path,
    tracks: &[PathBuf],
    container: crate::core::export::Container,
    kbps: u32,
    mono: bool,
    split: bool,
) -> Result<(), String> {
    if tracks.is_empty() {
        return Ok(());
    }
    let tmp = video.with_file_name(format!(
        ".{}.amux.{}",
        video
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "out".into()),
        container.ext()
    ));
    let args = mux_args(video, tracks, container, kbps, mono, split, &tmp);
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
        let _ = std::fs::remove_file(&tmp);
        return Err("ffmpeg unavailable".into());
    };
    let out = guard
        .command()
        .args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    let backup = video.with_file_name(format!(
        ".{}.bak.{}",
        video
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "out".into()),
        container.ext()
    ));
    let _ = std::fs::remove_file(&backup);
    std::fs::rename(video, &backup).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })?;
    if let Err(e) = std::fs::rename(&tmp, video) {
        let _ = std::fs::rename(&backup, video);
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    let _ = std::fs::remove_file(&backup);
    Ok(())
}

pub struct Live {
    control: Control,
    dir: PathBuf,
    session: String,
    meter: Meter,
    tracks: Vec<(Source, Track)>,
    done: Vec<PathBuf>,
}

include!("audio.rsinc");

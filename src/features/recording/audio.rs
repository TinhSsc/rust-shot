use super::Control;
pub use crate::platform::audio::{
    apply_volume, peak_of, silence_frames_needed, wav_header, Meter, Source, CHANNELS, SAMPLE_RATE,
};
#[cfg(test)]
use crate::platform::audio::{
    list_devices, silence_bytes, AudioDevice, AudioTest, TestState, TEST_MAX_SECS,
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
use wasapi::{AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};
pub struct Track {
    pub path: PathBuf,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<u64>>,
}

impl Track {
    pub fn alive(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished())
    }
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
    errors: [Option<String>; 2],
    devices: [Option<String>; 2],
}

fn slot(source: Source) -> usize {
    match source {
        Source::Mic => 0,
        Source::System => 1,
    }
}

fn same_device(a: Option<&str>, b: Option<&str>) -> bool {
    a == b
}

impl Live {
    pub fn new(control: Control, dir: PathBuf, session: String) -> Self {
        Self {
            control,
            dir,
            session,
            meter: Meter::default(),
            tracks: Vec::new(),
            done: Vec::new(),
            errors: [None, None],
            devices: [None, None],
        }
    }
    pub fn meter(&self) -> Meter {
        self.meter.clone()
    }
    /// True only while a capture thread for the source is still running; a
    /// thread that died after a device loss no longer counts as recording.
    pub fn has_source(&self, source: Source) -> bool {
        self.tracks.iter().any(|(s, t)| *s == source && t.alive())
    }
    pub fn error(&self, source: Source) -> Option<&str> {
        self.errors[slot(source)].as_deref()
    }
    fn matches_one(&self, source: Source, want: bool, device: Option<&str>) -> bool {
        let running = self.has_source(source);
        if want {
            running && same_device(self.devices[slot(source)].as_deref(), device)
        } else {
            !running
        }
    }
    pub fn matches_config(&self, cfg: &Config) -> bool {
        self.matches_one(Source::Mic, cfg.mic, cfg.mic_device.as_deref())
            && self.matches_one(Source::System, cfg.system, cfg.system_device.as_deref())
    }
    pub fn sync(&mut self, cfg: &Config) {
        self.set(
            Source::Mic,
            cfg.mic,
            cfg.mic_device.as_deref(),
            cfg.mic_volume,
        );
        self.set(
            Source::System,
            cfg.system,
            cfg.system_device.as_deref(),
            cfg.system_volume,
        );
    }
    fn set(&mut self, source: Source, want: bool, device: Option<&str>, volume: u8) {
        let i = slot(source);
        let name = match source {
            Source::Mic => "mic",
            Source::System => "system",
        };
        if let Some(pos) = self
            .tracks
            .iter()
            .position(|(s, t)| *s == source && !t.alive())
        {
            // A dead capture thread keeps its WAV for muxing, then the source
            // is restarted below when it is still wanted.
            let (_, track) = self.tracks.remove(pos);
            let path = track.path.clone();
            let _ = track.stop();
            if !self.done.contains(&path) {
                self.done.push(path);
            }
        }
        let running = self.has_source(source);
        if !want {
            if let Some(pos) = self.tracks.iter().position(|(s, _)| *s == source) {
                let (_, track) = self.tracks.remove(pos);
                let path = track.path.clone();
                let _ = track.stop();
                if !self.done.contains(&path) {
                    self.done.push(path);
                }
            }
            self.errors[i] = None;
            self.devices[i] = None;
            return;
        }
        if running && same_device(self.devices[i].as_deref(), device) {
            self.errors[i] = None;
            return;
        }
        // Device changed: finish the current segment and append a new one.
        if let Some(pos) = self.tracks.iter().position(|(s, _)| *s == source) {
            let (_, track) = self.tracks.remove(pos);
            let path = track.path.clone();
            let _ = track.stop();
            if !self.done.contains(&path) {
                self.done.push(path);
            }
        }
        if let Err(e) = std::fs::create_dir_all(&self.dir) {
            let msg = format!("audio dir failed: {e}");
            if self.errors[i].as_deref() != Some(msg.as_str()) {
                crate::logging::event("AUDIO", &msg);
            }
            self.errors[i] = Some(e.to_string());
            self.devices[i] = None;
            return;
        }
        let path = self.dir.join(format!("{}.{name}.wav", self.session));
        match start(
            source,
            device,
            volume,
            &path,
            self.meter.clone(),
            self.control.clone(),
            self.done.contains(&path),
        ) {
            Ok(track) => {
                self.done.retain(|p| p != &path);
                self.tracks.push((source, track));
                self.devices[i] = device.map(str::to_owned);
                self.errors[i] = None;
            }
            Err(e) => {
                let msg = format!("{name} start failed: {e}");
                if self.errors[i].as_deref() != Some(e.as_str()) {
                    crate::logging::event("AUDIO", &msg);
                }
                self.errors[i] = Some(e);
                self.devices[i] = None;
            }
        }
    }
    pub fn stop(mut self) -> Vec<PathBuf> {
        let mut paths = std::mem::take(&mut self.done);
        for (_, t) in self.tracks.drain(..) {
            let p = t.path.clone();
            let _ = t.stop();
            paths.push(p);
        }
        paths
    }
}

include!("audio.rsinc");

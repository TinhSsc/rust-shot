use std::{
    fs::File,
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use wasapi::{AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
const BYTES_PER_FRAME: usize = CHANNELS as usize * 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Mic,
    System,
}

#[derive(Clone, Default)]
pub struct Meter {
    mic: Arc<AtomicU32>,
    system: Arc<AtomicU32>,
}

impl Meter {
    pub fn set(&self, source: Source, peak: f32) {
        let v = peak.clamp(0., 1.).to_bits();
        match source {
            Source::Mic => self.mic.store(v, Ordering::Relaxed),
            Source::System => self.system.store(v, Ordering::Relaxed),
        }
    }
    #[cfg(test)]
    pub fn levels(&self) -> (f32, f32) {
        (
            f32::from_bits(self.mic.load(Ordering::Relaxed)),
            f32::from_bits(self.system.load(Ordering::Relaxed)),
        )
    }
}

pub fn list_devices(source: Source) -> Vec<AudioDevice> {
    let _ = wasapi::initialize_mta();
    let direction = match source {
        Source::Mic => Direction::Capture,
        Source::System => Direction::Render,
    };
    let Ok(enumerator) = DeviceEnumerator::new() else {
        return Vec::new();
    };
    let Ok(collection) = enumerator.get_device_collection(direction) else {
        return Vec::new();
    };
    let Ok(count) = collection.get_nbr_devices() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..count {
        let Ok(device) = collection.get_device_at_index(i) else {
            continue;
        };
        let Ok(id) = device.get_id() else {
            continue;
        };
        let name = device.get_friendlyname().unwrap_or_else(|_| id.clone());
        out.push(AudioDevice { id, name });
    }
    out
}

pub fn peak_of(samples: &[u8]) -> f32 {
    let mut peak = 0f32;
    for chunk in samples.chunks_exact(4) {
        let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]).abs();
        if v > peak {
            peak = v;
        }
    }
    peak.min(1.)
}

pub fn apply_volume(samples: &mut [u8], volume: u8) {
    let gain = volume.min(100) as f32 / 100.;
    if (gain - 1.).abs() < f32::EPSILON {
        return;
    }
    for chunk in samples.chunks_exact_mut(4) {
        let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) * gain;
        chunk.copy_from_slice(&v.to_le_bytes());
    }
}

pub fn silence_bytes(frames: u64) -> Vec<u8> {
    vec![0u8; frames as usize * BYTES_PER_FRAME]
}

pub fn wav_header(data_bytes: u64) -> [u8; 44] {
    let mut h = [0u8; 44];
    let byte_rate = SAMPLE_RATE * CHANNELS as u32 * 4;
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&((36 + data_bytes).min(u32::MAX as u64) as u32).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&3u16.to_le_bytes());
    h[22..24].copy_from_slice(&CHANNELS.to_le_bytes());
    h[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes());
    h[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    h[32..34].copy_from_slice(&(BYTES_PER_FRAME as u16).to_le_bytes());
    h[34..36].copy_from_slice(&32u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&(data_bytes.min(u32::MAX as u64) as u32).to_le_bytes());
    h
}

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
                &stop_thread,
                &meter,
                &tx,
            );
            if let Err(e) = result {
                let _ = tx.send(Err(e));
            }
            // Return bytes written for diagnostics.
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

fn run_capture(
    source: Source,
    device_id: Option<&str>,
    volume: u8,
    path: &Path,
    stop: &AtomicBool,
    meter: &Meter,
    ready: &std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let _ = wasapi::initialize_mta();
    let direction = match source {
        Source::Mic => Direction::Capture,
        Source::System => Direction::Render,
    };
    let enumerator = DeviceEnumerator::new().map_err(|e| e.to_string())?;
    let device = match device_id {
        Some(id) if !id.is_empty() => enumerator.get_device(id).map_err(|e| e.to_string())?,
        _ => enumerator
            .get_default_device(direction)
            .map_err(|e| e.to_string())?,
    };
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
    let mut file = File::create(path).map_err(|e| e.to_string())?;
    file.write_all(&wav_header(0)).map_err(|e| e.to_string())?;
    client.start_stream().map_err(|e| e.to_string())?;
    let _ = ready.send(Ok(()));
    let mut buf = vec![0u8; BYTES_PER_FRAME * 4800];
    let mut data_bytes: u64 = 0;
    let mut last = Instant::now();
    while !stop.load(Ordering::SeqCst) {
        let pending = capture
            .get_next_packet_size()
            .map_err(|e| e.to_string())?
            .unwrap_or(0) as usize;
        if pending > 0 {
            let frames = pending.min(buf.len() / BYTES_PER_FRAME);
            let slice = &mut buf[..frames * BYTES_PER_FRAME];
            let (read, _info) = capture.read_from_device(slice).map_err(|e| e.to_string())?;
            let bytes = read as usize * BYTES_PER_FRAME;
            if bytes > 0 {
                apply_volume(&mut slice[..bytes], volume);
                meter.set(source, peak_of(&slice[..bytes]));
                file.write_all(&slice[..bytes]).map_err(|e| e.to_string())?;
                data_bytes += bytes as u64;
                last = Instant::now();
            }
            continue;
        }
        // WASAPI loopback stops delivering packets while the endpoint is silent.
        // Keep the timeline by writing silence when no packet arrives for a while.
        if last.elapsed() >= Duration::from_millis(40) {
            let frames = 4800u64;
            let zeros = silence_bytes(frames);
            file.write_all(&zeros).map_err(|e| e.to_string())?;
            data_bytes += zeros.len() as u64;
            meter.set(source, 0.);
            last = Instant::now();
        }
        let _ = event.wait_for_event(10);
    }
    let _ = client.stop_stream();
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
    pub fn active(&self) -> bool {
        self.mic || self.system
    }
}

pub struct Capture {
    mix: Option<Mix>,
    pub error: Option<String>,
}

impl Capture {
    pub fn start(cfg: &Config) -> Self {
        if !cfg.active() {
            return Self {
                mix: None,
                error: None,
            };
        }
        match start_mix(
            cfg.mic,
            cfg.system,
            cfg.mic_device.as_deref(),
            cfg.system_device.as_deref(),
            cfg.mic_volume,
            cfg.system_volume,
            &cfg.dir,
            &cfg.session,
        ) {
            Ok(mix) => Self {
                mix: Some(mix),
                error: None,
            },
            Err(e) => Self {
                mix: None,
                error: Some(e),
            },
        }
    }
    pub fn stop(mut self) -> Vec<PathBuf> {
        match self.mix.take() {
            Some(mix) => mix.stop(),
            None => Vec::new(),
        }
    }
}

pub fn probe_level(source: Source, device_id: Option<&str>, millis: u64) -> Result<f32, String> {
    let _ = wasapi::initialize_mta();
    let direction = match source {
        Source::Mic => Direction::Capture,
        Source::System => Direction::Render,
    };
    let enumerator = DeviceEnumerator::new().map_err(|e| e.to_string())?;
    let device = match device_id {
        Some(id) if !id.is_empty() => enumerator.get_device(id).map_err(|e| e.to_string())?,
        _ => enumerator
            .get_default_device(direction)
            .map_err(|e| e.to_string())?,
    };
    let mut client: AudioClient = device.get_iaudioclient().map_err(|e| e.to_string())?;
    let format = WaveFormat::new(
        32,
        32,
        SampleType::Float,
        SAMPLE_RATE as usize,
        CHANNELS as usize,
        None,
    );
    let (default_period, _) = client.get_device_period().map_err(|e| e.to_string())?;
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: default_period,
    };
    client
        .initialize_client(&format, Direction::Capture, mode, None)
        .map_err(|e| e.to_string())?;
    let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
    let capture = client.get_audiocaptureclient().map_err(|e| e.to_string())?;
    client.start_stream().map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; BYTES_PER_FRAME * 4800];
    let mut peak = 0f32;
    let deadline = Instant::now() + Duration::from_millis(millis);
    while Instant::now() < deadline {
        let pending = capture
            .get_next_packet_size()
            .map_err(|e| e.to_string())?
            .unwrap_or(0) as usize;
        if pending > 0 {
            let frames = pending.min(buf.len() / BYTES_PER_FRAME);
            let slice = &mut buf[..frames * BYTES_PER_FRAME];
            let (read, _) = capture.read_from_device(slice).map_err(|e| e.to_string())?;
            let bytes = read as usize * BYTES_PER_FRAME;
            if bytes > 0 {
                let p = peak_of(&slice[..bytes]);
                if p > peak {
                    peak = p;
                }
            }
            continue;
        }
        let _ = event.wait_for_event(10);
    }
    let _ = client.stop_stream();
    Ok(peak)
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
    let codec = container.audio_codec();
    let tmp = video.with_file_name(format!(
        ".{}.amux.{}",
        video
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "out".into()),
        container.ext()
    ));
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
    let filter = if tracks.len() > 1 && !split {
        let inputs: String = (1..=tracks.len())
            .map(|i| format!("[{i}:a]"))
            .collect::<Vec<_>>()
            .join("");
        format!("{inputs}amix=inputs={}:duration=longest[a]", tracks.len())
    } else {
        "[1:a]apad[a]".to_string()
    };
    args.extend(["-filter_complex".into(), filter]);
    args.extend(["-map".into(), "0:v:0".into()]);
    if tracks.len() > 1 && split {
        for i in 1..=tracks.len() {
            args.push("-map".into());
            args.push(format!("{i}:a"));
        }
    } else {
        args.extend(["-map".into(), "[a]".into()]);
    }
    args.extend(["-c:v".into(), "copy".into()]);
    args.extend(["-c:a".into(), codec.into()]);
    args.extend(["-b:a".into(), format!("{kbps}k")]);
    if mono {
        args.extend(["-ac".into(), "1".into()]);
    }
    if !(tracks.len() > 1 && split) {
        args.extend(["-shortest".into()]);
    }
    args.push(tmp.display().to_string());
    let out = std::process::Command::new("ffmpeg.exe")
        .creation_flags(0x08000000)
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
    std::fs::rename(&tmp, video).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}
pub struct Mix {
    pub tracks: Vec<Track>,
}

impl Mix {
    pub fn stop(mut self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for t in self.tracks.drain(..) {
            let p = t.path.clone();
            let _ = t.stop();
            paths.push(p);
        }
        paths
    }
}

pub fn start_mix(
    mic: bool,
    system: bool,
    mic_device: Option<&str>,
    system_device: Option<&str>,
    mic_volume: u8,
    system_volume: u8,
    dir: &Path,
    session: &str,
) -> Result<Mix, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let meter = Meter::default();
    let mut tracks = Vec::new();
    if mic {
        let p = dir.join(format!("{session}.mic.wav"));
        tracks.push(start(
            Source::Mic,
            mic_device,
            mic_volume,
            &p,
            meter.clone(),
        )?);
    }
    if system {
        let p = dir.join(format!("{session}.system.wav"));
        tracks.push(start(
            Source::System,
            system_device,
            system_volume,
            &p,
            meter.clone(),
        )?);
    }
    Ok(Mix { tracks })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_has_riff_wave_and_float_format() {
        let h = wav_header(96_000);
        assert_eq!(&h[0..4], b"RIFF");
        assert_eq!(&h[8..12], b"WAVE");
        assert_eq!(&h[12..16], b"fmt ");
        assert_eq!(u16::from_le_bytes([h[20], h[21]]), 3);
        assert_eq!(u16::from_le_bytes([h[22], h[23]]), CHANNELS);
        assert_eq!(
            u32::from_le_bytes([h[24], h[25], h[26], h[27]]),
            SAMPLE_RATE
        );
        assert_eq!(&h[36..40], b"data");
        assert_eq!(u32::from_le_bytes([h[40], h[41], h[42], h[43]]), 96_000);
    }

    #[test]
    fn peak_of_returns_max_absolute_sample() {
        let mut bytes = Vec::new();
        for v in [0.0f32, -0.5, 0.25, 0.75] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        assert!((peak_of(&bytes) - 0.75).abs() < 1e-6);
        assert_eq!(peak_of(&[]), 0.0);
    }

    #[test]
    fn apply_volume_scales_samples_and_keeps_zero() {
        let mut bytes = Vec::new();
        for v in [0.0f32, 0.5, -1.0] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        apply_volume(&mut bytes, 50);
        let out: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        assert_eq!(out[0], 0.0);
        assert!((out[1] - 0.25).abs() < 1e-6);
        assert!((out[2] + 0.5).abs() < 1e-6);
    }

    #[test]
    fn silence_bytes_is_all_zero_and_sized_by_frames() {
        let s = silence_bytes(10);
        assert_eq!(s.len(), 10 * BYTES_PER_FRAME);
        assert!(s.iter().all(|b| *b == 0));
    }

    #[test]
    fn meter_round_trips_peak_values() {
        let m = Meter::default();
        m.set(Source::Mic, 0.4);
        m.set(Source::System, 0.9);
        let (mic, system) = m.levels();
        assert!((mic - 0.4).abs() < 1e-6);
        assert!((system - 0.9).abs() < 1e-6);
    }
}

use super::Control;
use std::{
    fs::File,
    io::Write,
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
const SILENCE_TOLERANCE_FRAMES: u64 = SAMPLE_RATE as u64 / 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

fn open_device(
    enumerator: &DeviceEnumerator,
    direction: Direction,
    device_id: Option<&str>,
) -> Result<wasapi::Device, String> {
    if let Some(id) = device_id.filter(|s| !s.is_empty()) {
        if let Ok(device) = enumerator.get_device(id) {
            return Ok(device);
        }
        crate::logging::event("AUDIO", "saved device not found, using default");
    }
    enumerator
        .get_default_device(direction)
        .map_err(|e| e.to_string())
}

pub fn peak_of(samples: &[u8]) -> f32 {
    let mut peak = 0f32;
    for chunk in samples.as_chunks::<4>().0 {
        let v = f32::from_le_bytes(*chunk).abs();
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
    for chunk in samples.as_chunks_mut::<4>().0 {
        let v = f32::from_le_bytes(*chunk) * gain;
        chunk.copy_from_slice(&v.to_le_bytes());
    }
}

pub fn silence_bytes(frames: u64) -> Vec<u8> {
    vec![0u8; frames as usize * BYTES_PER_FRAME]
}

fn write_silence(file: &mut File, frames: u64) -> std::io::Result<()> {
    let chunk = silence_bytes(SAMPLE_RATE as u64 / 2);
    let mut left = frames;
    while left > 0 {
        let n = left.min(SAMPLE_RATE as u64 / 2);
        file.write_all(&chunk[..n as usize * BYTES_PER_FRAME])?;
        left -= n;
    }
    Ok(())
}

pub fn silence_frames_needed(written: u64, elapsed: Duration) -> u64 {
    let target = (elapsed.as_secs_f64() * SAMPLE_RATE as f64) as u64;
    target.saturating_sub(written)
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
    while !stop.load(Ordering::SeqCst) {
        let snap = control.snapshot();
        if snap.stopped {
            break;
        }
        if snap.paused {
            drain(&capture, &mut buf);
            let _ = event.wait_for_event(10);
            continue;
        }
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
                written_frames += read as u64;
            }
            continue;
        }
        // WASAPI loopback stops delivering packets while the endpoint is silent.
        // Fill the gap from the shared recording clock so audio stays in sync.
        let gap = silence_frames_needed(written_frames, snap.elapsed);
        if gap > SILENCE_TOLERANCE_FRAMES {
            write_silence(&mut file, gap).map_err(|e| e.to_string())?;
            written_frames += gap;
            meter.set(source, 0.);
        }
        let _ = event.wait_for_event(10);
    }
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

pub const TEST_MAX_SECS: u64 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TestState {
    #[default]
    Idle,
    Recording,
    Ready,
    Playing,
    Paused,
}

pub struct AudioTest {
    pub source: Source,
    pub state: TestState,
    pub samples: Vec<u8>,
    pub started: Option<Instant>,
    pub position: usize,
    pub peak: f32,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<Vec<u8>>>,
    play_stop: Arc<AtomicBool>,
    play_handle: Option<thread::JoinHandle<()>>,
}

impl Default for AudioTest {
    fn default() -> Self {
        Self {
            source: Source::Mic,
            state: TestState::Idle,
            samples: Vec::new(),
            started: None,
            position: 0,
            peak: 0.,
            stop: Arc::new(AtomicBool::new(false)),
            handle: None,
            play_stop: Arc::new(AtomicBool::new(false)),
            play_handle: None,
        }
    }
}

impl AudioTest {
    pub fn duration_secs(&self) -> f32 {
        self.samples.len() as f32 / (BYTES_PER_FRAME * SAMPLE_RATE as usize) as f32
    }
    pub fn elapsed_secs(&self) -> f32 {
        match self.state {
            TestState::Recording => self
                .started
                .map(|t| t.elapsed().as_secs_f32().min(TEST_MAX_SECS as f32))
                .unwrap_or(0.),
            _ => self.duration_secs(),
        }
    }
    pub fn start_record(&mut self, source: Source, device: Option<&str>, volume: u8) {
        self.cancel();
        self.source = source;
        self.samples.clear();
        self.position = 0;
        self.peak = 0.;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let device = device.map(str::to_owned);
        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
        let handle = thread::Builder::new()
            .name("audio-test".into())
            .spawn(move || run_test_capture(source, device.as_deref(), volume, &stop_thread, &tx))
            .ok();
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => {
                self.stop = stop;
                self.handle = handle;
                self.started = Some(Instant::now());
                self.state = TestState::Recording;
            }
            Ok(Err(e)) => {
                stop.store(true, Ordering::SeqCst);
                if let Some(h) = handle {
                    let _ = h.join();
                }
                crate::logging::event("AUDIO", &format!("test capture failed: {e}"));
                self.state = TestState::Idle;
            }
            Err(_) => {
                stop.store(true, Ordering::SeqCst);
                if let Some(h) = handle {
                    let _ = h.join();
                }
                self.state = TestState::Idle;
            }
        }
    }
    pub fn stop_record(&mut self) {
        if self.state != TestState::Recording {
            return;
        }
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            if let Ok(samples) = h.join() {
                self.samples = samples;
            }
        }
        self.peak = peak_of(&self.samples);
        self.position = 0;
        self.state = if self.samples.is_empty() {
            TestState::Idle
        } else {
            TestState::Ready
        };
    }
    pub fn tick(&mut self) {
        if self.state == TestState::Recording
            && self
                .started
                .is_some_and(|t| t.elapsed() >= Duration::from_secs(TEST_MAX_SECS))
        {
            self.stop_record();
        }
        if matches!(self.state, TestState::Playing) && self.play_handle.is_none() {
            self.state = TestState::Ready;
            self.position = 0;
        }
    }
    pub fn play(&mut self) {
        if self.samples.is_empty()
            || matches!(self.state, TestState::Recording | TestState::Playing)
        {
            return;
        }
        let start_at = if self.state == TestState::Paused {
            self.position
        } else {
            0
        };
        let data = self.samples[start_at.min(self.samples.len())..].to_vec();
        if data.is_empty() {
            self.state = TestState::Ready;
            self.position = 0;
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let handle = thread::Builder::new()
            .name("audio-test-play".into())
            .spawn(move || {
                let _ = play_samples(&data, &stop_thread);
            })
            .ok();
        self.play_stop = stop;
        self.play_handle = handle;
        self.state = TestState::Playing;
    }
    pub fn pause(&mut self) {
        if self.state != TestState::Playing {
            return;
        }
        self.stop_play();
        self.state = TestState::Paused;
    }
    pub fn stop_play(&mut self) {
        self.play_stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.play_handle.take() {
            let _ = h.join();
        }
    }
    pub fn clear(&mut self) {
        self.cancel();
        self.samples.clear();
        self.position = 0;
        self.peak = 0.;
        self.state = TestState::Idle;
    }
    pub fn cancel(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        self.stop_play();
        if self.state == TestState::Recording {
            self.state = TestState::Idle;
        }
    }
}

impl Drop for AudioTest {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.play_stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        if let Some(h) = self.play_handle.take() {
            let _ = h.join();
        }
    }
}

fn run_test_capture(
    source: Source,
    device_id: Option<&str>,
    volume: u8,
    stop: &AtomicBool,
    ready: &std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Vec<u8> {
    let _ = wasapi::initialize_mta();
    let direction = match source {
        Source::Mic => Direction::Capture,
        Source::System => Direction::Render,
    };
    let result = (|| -> Result<Vec<u8>, String> {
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
        let _ = ready.send(Ok(()));
        let mut buf = vec![0u8; BYTES_PER_FRAME * 4800];
        let mut out: Vec<u8> = Vec::new();
        let max_bytes = TEST_MAX_SECS as usize * SAMPLE_RATE as usize * BYTES_PER_FRAME;
        let started = Instant::now();
        let mut last = Instant::now();
        while !stop.load(Ordering::SeqCst) && out.len() < max_bytes {
            if started.elapsed() >= Duration::from_secs(TEST_MAX_SECS) {
                break;
            }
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
                    apply_volume(&mut slice[..bytes], volume);
                    out.extend_from_slice(&slice[..bytes]);
                    last = Instant::now();
                }
                continue;
            }
            if last.elapsed() >= Duration::from_millis(40) {
                let frames = (SAMPLE_RATE / 25) as usize;
                out.extend_from_slice(&silence_bytes(frames as u64));
                last = Instant::now();
            }
            let _ = event.wait_for_event(10);
        }
        let _ = client.stop_stream();
        Ok(out)
    })();
    match result {
        Ok(samples) => samples,
        Err(e) => {
            let _ = ready.send(Err(e));
            Vec::new()
        }
    }
}

fn play_samples(data: &[u8], stop: &AtomicBool) -> Result<(), String> {
    let _ = wasapi::initialize_mta();
    let enumerator = DeviceEnumerator::new().map_err(|e| e.to_string())?;
    let device = enumerator
        .get_default_device(Direction::Render)
        .map_err(|e| e.to_string())?;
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
        .initialize_client(&format, Direction::Render, mode, None)
        .map_err(|e| e.to_string())?;
    let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
    let render = client.get_audiorenderclient().map_err(|e| e.to_string())?;
    client.start_stream().map_err(|e| e.to_string())?;
    let mut offset = 0usize;
    while offset < data.len() && !stop.load(Ordering::SeqCst) {
        let space = client
            .get_available_space_in_frames()
            .map_err(|e| e.to_string())? as usize;
        if space > 0 {
            let frames = space.min((data.len() - offset) / BYTES_PER_FRAME);
            if frames > 0 {
                render
                    .write_to_device(&data[offset..offset + frames * BYTES_PER_FRAME], None)
                    .map_err(|e| e.to_string())?;
                offset += frames * BYTES_PER_FRAME;
            }
        }
        let _ = event.wait_for_event(10);
    }
    let _ = client.stop_stream();
    Ok(())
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

impl Live {
    pub fn new(control: Control, dir: PathBuf, session: String) -> Self {
        Self {
            control,
            dir,
            session,
            meter: Meter::default(),
            tracks: Vec::new(),
            done: Vec::new(),
        }
    }
    pub fn matches_sources(&self, mic: bool, system: bool) -> bool {
        self.tracks.iter().any(|(s, _)| *s == Source::Mic) == mic
            && self.tracks.iter().any(|(s, _)| *s == Source::System) == system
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
        let running = self.tracks.iter().any(|(s, _)| *s == source);
        if want && !running {
            if let Err(e) = std::fs::create_dir_all(&self.dir) {
                crate::logging::event("AUDIO", &format!("audio dir failed: {e}"));
                return;
            }
            let name = match source {
                Source::Mic => "mic",
                Source::System => "system",
            };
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
                }
                Err(e) => crate::logging::event("AUDIO", &format!("{name} start failed: {e}")),
            }
        } else if !want && running {
            if let Some(pos) = self.tracks.iter().position(|(s, _)| *s == source) {
                let (_, track) = self.tracks.remove(pos);
                let path = track.path.clone();
                let _ = track.stop();
                self.done.push(path);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_microphone_after_mute_only_pads_the_gap() {
        let frames = resume_frames(44 + SAMPLE_RATE as u64 * BYTES_PER_FRAME as u64).unwrap();
        assert_eq!(frames, 48000);
        assert_eq!(silence_frames_needed(frames, Duration::from_secs(3)), 96000);
        assert!(resume_frames(43).is_err());
        assert!(resume_frames(45).is_err());
    }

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

    #[test]
    fn silence_frames_follow_the_recording_clock() {
        assert_eq!(silence_frames_needed(0, Duration::from_millis(100)), 4800);
        assert_eq!(silence_frames_needed(4800, Duration::from_millis(100)), 0);
        assert_eq!(silence_frames_needed(9600, Duration::from_millis(100)), 0);
        assert_eq!(silence_frames_needed(0, Duration::ZERO), 0);
    }

    #[test]
    fn config_active_only_when_a_source_is_enabled() {
        let s = crate::settings::Settings::default();
        let dir = std::env::temp_dir();
        let mut cfg = Config::from_settings(&s, "s", &dir);
        assert!(!cfg.active());
        cfg.mic = true;
        assert!(cfg.active());
        cfg.mic = false;
        cfg.system = true;
        assert!(cfg.active());
    }

    #[test]
    fn mux_args_mix_tracks_without_volume_normalisation() {
        let args = mux_args(
            Path::new("v.mp4"),
            &[PathBuf::from("a.wav"), PathBuf::from("b.wav")],
            crate::core::export::Container::Mp4,
            192,
            false,
            false,
            Path::new("o.mp4"),
        );
        let joined = args.join(" ");
        assert!(joined.contains("amix=inputs=2:duration=longest:normalize=0"));
        assert!(joined.contains("-c:a aac"));
        assert!(joined.contains("-shortest"));
    }

    #[test]
    fn mux_args_split_maps_each_track_separately() {
        let args = mux_args(
            Path::new("v.mp4"),
            &[PathBuf::from("a.wav"), PathBuf::from("b.wav")],
            crate::core::export::Container::Mp4,
            192,
            true,
            true,
            Path::new("o.mp4"),
        );
        let joined = args.join(" ");
        assert!(joined.contains("-map 1:a"));
        assert!(joined.contains("-map 2:a"));
        assert!(joined.contains("-ac 1"));
        assert!(!joined.contains("amix"));
        assert!(!joined.contains("-shortest"));
    }

    #[test]
    fn mux_args_single_track_pads_audio_to_video_length() {
        let args = mux_args(
            Path::new("v.webm"),
            &[PathBuf::from("a.wav")],
            crate::core::export::Container::Webm,
            128,
            false,
            false,
            Path::new("o.webm"),
        );
        let joined = args.join(" ");
        assert!(joined.contains("[1:a]apad[a]"));
        assert!(joined.contains("-c:a libopus"));
        assert!(joined.contains("-shortest"));
    }

    fn ffmpeg_available() -> bool {
        std::process::Command::new("ffmpeg.exe")
            .arg("-version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok()
    }

    #[test]
    fn mux_adds_audio_track_to_existing_video() {
        if !ffmpeg_available() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-mux-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let video = dir.join("v.mp4");
        let wav = dir.join("a.wav");
        let make_video = std::process::Command::new("ffmpeg.exe")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=c=black:s=160x90:r=30:d=0.5",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&video)
            .status()
            .unwrap();
        assert!(make_video.success());
        let make_wav = std::process::Command::new("ffmpeg.exe")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000:duration=0.5",
                "-ac",
                "2",
                "-c:a",
                "pcm_f32le",
            ])
            .arg(&wav)
            .status()
            .unwrap();
        assert!(make_wav.success());
        mux(
            &video,
            &[wav.clone()],
            crate::core::export::Container::Mp4,
            192,
            false,
            false,
        )
        .unwrap();
        let probe = std::process::Command::new("ffprobe.exe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type",
                "-of",
                "csv=p=0",
            ])
            .arg(&video)
            .output()
            .unwrap();
        let streams = String::from_utf8_lossy(&probe.stdout);
        assert!(streams.contains("video"), "{streams}");
        assert!(streams.contains("audio"), "{streams}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mic_capture_writes_wav_when_a_device_exists() {
        if list_devices(Source::Mic).is_empty() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-mic-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        let control = Control::default();
        control.begin();
        control.mark_ready();
        let cfg = Config {
            mic: true,
            system: false,
            mic_device: None,
            system_device: None,
            mic_volume: 80,
            system_volume: 80,
            split: false,
            session: "mic".into(),
            dir: dir.clone(),
        };
        let mut live = Live::new(control.clone(), dir.clone(), "mic".into());
        live.sync(&cfg);
        thread::sleep(Duration::from_millis(400));
        let tracks = live.stop();
        assert_eq!(tracks.len(), 1);
        let bytes = std::fs::read(&tracks[0]).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert!(bytes.len() > 44, "no audio frames written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn live_starts_and_stops_mic_when_toggled_mid_recording() {
        if list_devices(Source::Mic).is_empty() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-shot-live-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        let control = Control::default();
        control.begin();
        control.mark_ready();
        let mut cfg = Config {
            mic: false,
            system: false,
            mic_device: None,
            system_device: None,
            mic_volume: 80,
            system_volume: 80,
            split: false,
            session: "live".into(),
            dir: dir.clone(),
        };
        let mut live = Live::new(control.clone(), dir.clone(), "live".into());
        live.sync(&cfg);
        assert!(live.tracks.is_empty());
        cfg.mic = true;
        live.sync(&cfg);
        assert_eq!(live.tracks.len(), 1);
        thread::sleep(Duration::from_millis(200));
        cfg.mic = false;
        live.sync(&cfg);
        assert!(live.tracks.is_empty());
        let tracks = live.stop();
        assert_eq!(tracks.len(), 1, "stopped track is kept for muxing");
        let bytes = std::fs::read(&tracks[0]).unwrap();
        assert!(bytes.len() > 44);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod test_engine_tests {
    use super::*;

    #[test]
    fn audio_test_starts_idle_and_clears_to_idle() {
        let mut test = AudioTest::default();
        assert_eq!(test.state, TestState::Idle);
        assert_eq!(test.duration_secs(), 0.0);
        test.clear();
        assert_eq!(test.state, TestState::Idle);
    }

    #[test]
    fn audio_test_records_into_memory_when_a_device_exists() {
        if list_devices(Source::Mic).is_empty() {
            return;
        }
        let mut test = AudioTest::default();
        test.start_record(Source::Mic, None, 80);
        assert_eq!(test.state, TestState::Recording);
        thread::sleep(Duration::from_millis(300));
        test.stop_record();
        assert_eq!(test.state, TestState::Ready);
        assert!(!test.samples.is_empty());
        assert!(test.duration_secs() > 0.05);
        assert!(test.duration_secs() <= TEST_MAX_SECS as f32 + 0.1);
    }

    #[test]
    fn audio_test_play_and_pause_transitions() {
        let mut test = AudioTest::default();
        test.samples = silence_bytes(4800);
        test.state = TestState::Ready;
        test.play();
        assert_eq!(test.state, TestState::Playing);
        test.pause();
        assert_eq!(test.state, TestState::Paused);
        test.clear();
        assert_eq!(test.state, TestState::Idle);
        assert!(test.samples.is_empty());
    }

    #[test]
    fn audio_test_auto_stops_at_limit() {
        let mut test = AudioTest::default();
        test.samples = silence_bytes(4800);
        test.state = TestState::Recording;
        test.started = Some(Instant::now() - Duration::from_secs(TEST_MAX_SECS + 1));
        test.tick();
        assert_eq!(test.state, TestState::Ready);
    }
}

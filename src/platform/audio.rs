use std::{
    fs::File,
    io::Write,
    path::Path,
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
pub(crate) const BYTES_PER_FRAME: usize = CHANNELS as usize * 4;
pub(crate) const SILENCE_TOLERANCE_FRAMES: u64 = SAMPLE_RATE as u64 / 20;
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

pub(crate) fn open_device(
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

pub(crate) fn write_silence(file: &mut File, frames: u64) -> std::io::Result<()> {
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

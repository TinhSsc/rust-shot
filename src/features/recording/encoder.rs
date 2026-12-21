use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VideoEncoder {
    Cpu,
    Nvenc,
    Qsv,
    Amf,
    Mf,
}
impl VideoEncoder {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Cpu => "libx264",
            Self::Nvenc => "h264_nvenc",
            Self::Qsv => "h264_qsv",
            Self::Amf => "h264_amf",
            Self::Mf => "h264_mf",
        }
    }
    pub(super) fn preset(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Cpu => Some(("preset", "veryfast")),
            Self::Nvenc => Some(("preset", "p4")),
            _ => None,
        }
    }
}
pub(super) const HARDWARE_PIXEL_RATE: u64 = 180_000_000;

fn cache() -> &'static Mutex<Option<VideoEncoder>> {
    static CACHE: OnceLock<Mutex<Option<VideoEncoder>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}
pub(super) fn cached() -> Option<VideoEncoder> {
    *cache().lock().unwrap_or_else(|e| e.into_inner())
}
fn store(value: VideoEncoder) {
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
}
fn choose(pixels: u64, available: Option<VideoEncoder>) -> VideoEncoder {
    if pixels >= HARDWARE_PIXEL_RATE {
        available.unwrap_or(VideoEncoder::Cpu)
    } else {
        VideoEncoder::Cpu
    }
}
pub(super) fn select(width: u32, height: u32, fps: u32) -> VideoEncoder {
    let pixels = width as u64 * height as u64 * fps.max(1) as u64;
    let available = cached();
    if pixels >= HARDWARE_PIXEL_RATE && available.is_none() {
        warm_after(Duration::ZERO);
    }
    choose(pixels, available)
}
fn choose_supported(mut probe: impl FnMut(&str) -> bool) -> VideoEncoder {
    for encoder in [
        VideoEncoder::Nvenc,
        VideoEncoder::Qsv,
        VideoEncoder::Amf,
        VideoEncoder::Mf,
    ] {
        if probe(encoder.name()) {
            return encoder;
        }
    }
    VideoEncoder::Cpu
}
fn try_encode(encoder: &str) -> bool {
    let Some(guard) = crate::core::ffmpeg::acquire(Duration::from_millis(200)) else {
        return false;
    };
    guard
        .command()
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=96x54:r=30:d=0.1",
            "-an",
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            encoder,
            "-f",
            "null",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
fn probe() -> VideoEncoder {
    choose_supported(try_encode)
}
pub(super) fn warm_after(delay: Duration) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if cached().is_some() || STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        let selected = probe();
        store(selected);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hardware_is_selected_only_when_pixel_rate_exceeds_threshold() {
        let nvenc = Some(VideoEncoder::Nvenc);
        assert_eq!(
            choose(1920 * 1080 * 30, nvenc),
            VideoEncoder::Cpu,
            "1080p30 stays on CPU"
        );
        assert_eq!(
            choose(1920 * 1080 * 60, nvenc),
            VideoEncoder::Cpu,
            "1080p60 stays on CPU"
        );
        assert_eq!(
            choose(3840 * 2160 * 30, nvenc),
            VideoEncoder::Nvenc,
            "4K30 uses probed hardware"
        );
        assert_eq!(
            choose(2560 * 1440 * 60, nvenc),
            VideoEncoder::Nvenc,
            "1440p60 uses probed hardware"
        );
        assert_eq!(
            choose(3840 * 2160 * 30, None),
            VideoEncoder::Cpu,
            "no probe falls back to CPU"
        );
    }
    #[test]
    fn probe_order_prefers_nvenc_then_qsv_then_amf_then_mf_then_cpu() {
        assert_eq!(
            choose_supported(|name| matches!(name, "h264_nvenc" | "h264_qsv")),
            VideoEncoder::Nvenc
        );
        assert_eq!(
            choose_supported(|name| name == "h264_qsv"),
            VideoEncoder::Qsv
        );
        assert_eq!(
            choose_supported(|name| name == "h264_amf"),
            VideoEncoder::Amf
        );
        assert_eq!(choose_supported(|name| name == "h264_mf"), VideoEncoder::Mf);
        assert_eq!(choose_supported(|_| false), VideoEncoder::Cpu);
    }
}

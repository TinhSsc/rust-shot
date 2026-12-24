use super::{Background, ProbeCache};
use crate::core::export::plan::{OutputPlan, ResolvedPlan};
pub use crate::core::export::probe::{CheckReport, EncoderSupport, Load, OutputCheck};
use std::path::Path;

fn try_encode(encoder: &str) -> bool {
    let Some(guard) = crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5)) else {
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
        .output()
        .is_ok_and(|o| o.status.success())
}

pub fn device_fingerprint() -> String {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);
    format!(
        "{}|{threads}|{}",
        std::env::var("COMPUTERNAME").unwrap_or_default(),
        std::env::consts::ARCH
    )
}

pub fn detect(cache: &mut ProbeCache) -> EncoderSupport {
    let key = device_fingerprint();
    if cache.checked && cache.fingerprint != key {
        cache.checked = false;
        cache.nvenc = false;
        cache.qsv = false;
        cache.mf = false;
    }
    let support = EncoderSupport {
        nvenc: try_encode("h264_nvenc"),
        qsv: try_encode("h264_qsv"),
        mf: try_encode("h264_mf"),
        vp9: try_encode("libvpx-vp9"),
    };
    cache.nvenc = support.nvenc;
    cache.qsv = support.qsv;
    cache.mf = support.mf;
    cache.vp9 = support.vp9;
    cache.checked = true;
    cache.fingerprint = key;
    support
}

pub fn report(plan: &ResolvedPlan, support: EncoderSupport, dir: &Path) -> CheckReport {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8);
    let ram_gb = total_ram_gb();
    let disk_free_gb = free_gb(dir);
    let mut outputs = Vec::new();
    let mut total = 0f32;
    for output in &plan.outputs {
        let cost = output_cost(output);
        total += cost;
        outputs.push(OutputCheck {
            output_id: output.output_id.clone(),
            load: if cost > 0.9 { Load::Heavy } else { Load::Ok },
            percent: (cost / capacity(threads) * 100.).clamp(0., 999.) as u32,
        });
    }
    let load_percent = (total / capacity(threads) * 100.).clamp(0., 999.) as u32;
    CheckReport {
        threads,
        ram_gb,
        disk_free_gb,
        encoders: support,
        load_percent,
        deferred_suggested: load_percent > 85,
        outputs,
    }
}

fn capacity(threads: usize) -> f32 {
    (threads as f32 / 3.0).max(1.0)
}

pub fn output_cost(output: &OutputPlan) -> f32 {
    let pixels = output.width as f32 * output.height as f32 * output.fps.max(1) as f32;
    let base = pixels / (1920. * 1080. * 30.);
    let blur = if matches!(output.composition.background, Background::Blur { .. }) {
        1.35
    } else {
        1.0
    };
    let encoder = match output.encoder.as_str() {
        "h264_nvenc" | "h264_qsv" | "h264_mf" => 0.25,
        "libvpx-vp9" => 1.2,
        _ => 1.0,
    };
    (base * blur * encoder).max(0.02)
}

fn total_ram_gb() -> f64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return 0.;
    }
    status.ullTotalPhys as f64 / (1024. * 1024. * 1024.)
}

fn free_gb(dir: &Path) -> f64 {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let dir: Vec<u16> = dir
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut free = 0u64;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            dir.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        0.
    } else {
        free as f64 / (1024. * 1024. * 1024.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::export::{Codec, Container, RateControl};

    fn plan(encoder: &'static str, w: u32, h: u32, background: Background) -> OutputPlan {
        OutputPlan {
            output_id: "a".into(),
            name: "A".into(),
            source_w: 1920,
            source_h: 1080,
            width: w,
            height: h,
            fps: 30,
            video_kbps: 8000,
            audio_kbps: 0,
            audio: false,
            audio_mono: false,
            audio_split: false,
            codec: Codec::H264,
            container: Container::Mp4,
            encoder: encoder.into(),
            rate: RateControl::Vbr,
            gop: 60,
            composition: crate::features::export::Composition {
                layout: crate::features::export::FrameLayout::Contain,
                background,
                ..Default::default()
            },
            alpha: false,
            graph: String::new(),
            bg_inputs: Vec::new(),
            temp: "t".into(),
            final_path: "f".into(),
            sources: Vec::new(),
            ..Default::default()
        }
    }

    #[test]
    fn cost_counts_pixels_blur_and_encoder() {
        let cpu = output_cost(&plan(
            "libx264",
            1920,
            1080,
            Background::Solid { color: [0; 3] },
        ));
        assert!((cpu - 1.0).abs() < 0.01);
        let gpu = output_cost(&plan(
            "h264_nvenc",
            1920,
            1080,
            Background::Solid { color: [0; 3] },
        ));
        assert!(gpu < 0.3);
        let blur = output_cost(&plan(
            "libx264",
            1080,
            1920,
            Background::Blur { amount: 12. },
        ));
        assert!(blur > 1.3, "{blur}");
        let vertical = output_cost(&plan(
            "libx264",
            1080,
            1920,
            Background::Solid { color: [0; 3] },
        ));
        assert!((vertical - 1.0).abs() < 0.02);
    }

    #[test]
    fn capacity_scales_with_threads() {
        assert!(capacity(12) > capacity(4));
        assert_eq!(capacity(1), 1.0);
    }
}

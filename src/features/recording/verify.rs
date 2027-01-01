//! Post-recording metadata check for finished outputs. Warnings describe
//! mismatches between the resolved plan and the probed file; they are not
//! evidence that audio and video are in sync.

use crate::core::export::{Codec, Container};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Expected {
    pub container: Container,
    pub codec: Codec,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub audio: bool,
    pub duration: f64,
}

fn parse_rate(rate: &str) -> f64 {
    let mut parts = rate.split('/');
    let n = parts
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    let d = parts
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|d| *d != 0.0)
        .unwrap_or(1.0);
    if n == 0.0 {
        0.0
    } else {
        n / d
    }
}

pub fn warnings_from_probe(probe: Result<&[u8], &str>, expected: &Expected) -> Vec<String> {
    let bytes = match probe {
        Ok(b) => b,
        Err(e) => return vec![format!("ffprobe: {e}")],
    };
    let json: serde_json::Value = match serde_json::from_slice(bytes) {
        Ok(v) => v,
        Err(_) => return vec!["ffprobe: invalid output".into()],
    };
    let mut warnings = Vec::new();
    let format_name = json["format"]["format_name"].as_str().unwrap_or("");
    let container_ok = match expected.container {
        Container::Mp4 => format_name.contains("mp4"),
        Container::Mkv | Container::Webm => {
            format_name.contains("matroska") || format_name.contains("webm")
        }
        Container::Gif => format_name.contains("gif"),
    };
    if !container_ok {
        warnings.push(format!("container mismatch: {format_name}"));
    }
    let streams = json["streams"].as_array().cloned().unwrap_or_default();
    let video = streams
        .iter()
        .find(|s| s["codec_type"].as_str() == Some("video"));
    match video {
        None => warnings.push("video stream missing".into()),
        Some(v) => {
            let codec = v["codec_name"].as_str().unwrap_or("");
            let want = match expected.codec {
                Codec::H264 => "h264",
                Codec::Vp9 => "vp9",
            };
            if codec != want {
                warnings.push(format!("video codec mismatch: {codec}"));
            }
            let w = v["width"].as_u64().unwrap_or(0) as u32;
            let h = v["height"].as_u64().unwrap_or(0) as u32;
            if w != expected.width || h != expected.height {
                warnings.push(format!("resolution mismatch: {w}x{h}"));
            }
            let rate = v["r_frame_rate"].as_str().unwrap_or("");
            if (parse_rate(rate) - expected.fps as f64).abs() > 0.5 {
                warnings.push(format!("fps mismatch: {rate}"));
            }
        }
    }
    let has_audio = streams
        .iter()
        .any(|s| s["codec_type"].as_str() == Some("audio"));
    if has_audio != expected.audio {
        warnings.push(if expected.audio {
            "audio missing".into()
        } else {
            "audio unexpected".into()
        });
    }
    let duration = json["format"]["duration"]
        .as_str()
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);
    let tolerance = (expected.duration * 0.1).max(1.0);
    if (duration - expected.duration).abs() > tolerance {
        warnings.push(format!(
            "duration mismatch: {duration:.2}s vs {:.2}s",
            expected.duration
        ));
    }
    warnings
}

pub fn output_warnings(path: &Path, expected: &Expected) -> Vec<String> {
    let Some(guard) = crate::core::ffmpeg::acquire(Duration::from_secs(5)) else {
        return vec!["ffprobe: unavailable".into()];
    };
    let out = guard
        .probe_command()
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type,codec_name,width,height,r_frame_rate:format=duration,format_name",
            "-of",
            "json",
        ])
        .arg(path)
        .output();
    match out {
        Ok(o) if o.status.success() => warnings_from_probe(Ok(&o.stdout), expected),
        Ok(_) => vec!["ffprobe: failed".into()],
        Err(e) => vec![format!("ffprobe: {e}")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected() -> Expected {
        Expected {
            container: Container::Mp4,
            codec: Codec::H264,
            width: 320,
            height: 180,
            fps: 30,
            audio: true,
            duration: 2.0,
        }
    }

    const GOOD: &str = r#"{
        "streams": [
            {"codec_type":"video","codec_name":"h264","width":320,"height":180,"r_frame_rate":"30/1"},
            {"codec_type":"audio","codec_name":"aac"}
        ],
        "format": {"format_name":"mov,mp4,m4a,3gp,3g2,mj2","duration":"2.000000"}
    }"#;

    #[test]
    fn matching_metadata_has_no_warnings() {
        assert!(warnings_from_probe(Ok(GOOD.as_bytes()), &expected()).is_empty());
    }

    #[test]
    fn missing_audio_is_reported_when_expected() {
        let json = r#"{
            "streams": [{"codec_type":"video","codec_name":"h264","width":320,"height":180,"r_frame_rate":"30/1"}],
            "format": {"format_name":"mov,mp4,m4a,3gp,3g2,mj2","duration":"2.0"}
        }"#;
        let w = warnings_from_probe(Ok(json.as_bytes()), &expected());
        assert!(w.iter().any(|x| x == "audio missing"), "{w:?}");
    }

    #[test]
    fn unexpected_audio_is_reported_when_silent_expected() {
        let mut e = expected();
        e.audio = false;
        let w = warnings_from_probe(Ok(GOOD.as_bytes()), &e);
        assert!(w.iter().any(|x| x == "audio unexpected"), "{w:?}");
    }

    #[test]
    fn duration_mismatch_and_metadata_mismatches_are_reported() {
        let json = r#"{
            "streams": [{"codec_type":"video","codec_name":"vp9","width":640,"height":360,"r_frame_rate":"60/1"}],
            "format": {"format_name":"matroska,webm","duration":"9.0"}
        }"#;
        let w = warnings_from_probe(Ok(json.as_bytes()), &expected());
        assert!(
            w.iter().any(|x| x.starts_with("container mismatch")),
            "{w:?}"
        );
        assert!(
            w.iter().any(|x| x.starts_with("video codec mismatch")),
            "{w:?}"
        );
        assert!(
            w.iter().any(|x| x.starts_with("resolution mismatch")),
            "{w:?}"
        );
        assert!(w.iter().any(|x| x.starts_with("fps mismatch")), "{w:?}");
        assert!(w.iter().any(|x| x == "audio missing"), "{w:?}");
        assert!(
            w.iter().any(|x| x.starts_with("duration mismatch")),
            "{w:?}"
        );
    }

    #[test]
    fn tool_failure_and_invalid_output_become_warnings() {
        let w = warnings_from_probe(Err("unavailable"), &expected());
        assert_eq!(w, vec!["ffprobe: unavailable".to_owned()]);
        let w = warnings_from_probe(Ok(b"not json"), &expected());
        assert_eq!(w, vec!["ffprobe: invalid output".to_owned()]);
    }
}

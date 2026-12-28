use crate::core::export::*;
use crate::settings::Settings;

pub fn legacy(video: &Settings, prefix: &str) -> ExportSet {
    ExportSet {
        template: String::new(),
        mode: RunMode::Simultaneous,
        outputs: vec![OutputDraft {
            id: "main".into(),
            enabled: true,
            name: "Video".into(),
            preset: "custom".into(),
            level: "custom".into(),
            fit: Fit::Contain,
            anchor: [0.5, 0.5],
            quality: Quality::Custom,
            composition: Some(Composition {
                layout: FrameLayout::Contain,
                ..Default::default()
            }),
            follow_source: true,
            width: 1920,
            height: 1080,
            ratio: "source".into(),
            lock_ratio: true,
            fps: video.fps,
            fps_source: false,
            encode: EncodeDraft {
                container: Container::Mp4,
                codec: Codec::H264,
                video_kbps: video.bitrate_kbps,
                rate: RateControl::Vbr,
                gop: 0,
                encoder: Encoder::Auto,
                ..Default::default()
            },
            audio: AudioDraft {
                mode: AudioMode::Off,
                ..Default::default()
            },
            file: FileDraft {
                dir: None,
                prefix: prefix.to_owned(),
                suffix: String::new(),
                name: "{session}-{suffix}.{ext}".into(),
            },
        }],
    }
}

pub fn sync_legacy(set: &ExportSet, video: &mut Settings) {
    let Some(first) = set.outputs.iter().find(|o| o.enabled) else {
        return;
    };
    if !first.fps_source && (1..=120).contains(&first.fps) {
        video.fps = first.fps;
    }
    video.bitrate_kbps = first.encode.video_kbps.clamp(1000, 50_000);
    video.quality = first.quality.level().to_owned();
}

pub fn sync_output_encoding(set: &ExportSet, video: &mut Settings) {
    // Legacy settings combine capture and output FPS. The recording page owns capture FPS.
    let capture_fps = video.fps;
    sync_legacy(set, video);
    video.fps = capture_fps;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_encoding_fixed_output_preserves_capture_fps() {
        let mut video = Settings {
            fps: 60,
            ..Default::default()
        };
        let mut set = legacy(&video, "");
        set.outputs[0].fps = 24;
        sync_output_encoding(&set, &mut video);
        assert_eq!(video.fps, 60);
    }

    #[test]
    fn legacy_matches_old_settings() {
        let video = Settings {
            fps: 60,
            bitrate_kbps: 16_000,
            ..Default::default()
        };
        let set = legacy(&video, "rust-shot");
        assert_eq!(set.outputs.len(), 1);
        let out = &set.outputs[0];
        assert!(out.follow_source);
        assert_eq!((out.fps, out.encode.video_kbps), (60, 16_000));
        assert_eq!(out.encode.container, Container::Mp4);
        assert_eq!(out.audio.mode, AudioMode::Off);
        assert!(crate::core::export::validate::validate(&set).is_empty());
    }

    #[test]
    fn sync_writes_back_a_single_numeric_output() {
        let mut video = Settings::default();
        let mut set = legacy(&video, "");
        set.outputs[0].fps = 24;
        set.outputs[0].encode.video_kbps = 5000;
        sync_legacy(&set, &mut video);
        assert_eq!((video.fps, video.bitrate_kbps), (24, 5000));
    }
}

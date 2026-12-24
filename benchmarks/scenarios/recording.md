# Recording

Scenarios: `record_1080p30`, `record_1080p60`, `record_4k60`, `record_paused`.

- The sampler sums Rust Shot **and all child processes**, including FFmpeg (`ffmpeg_count`, `child_cpu_pct`, `child_private_mb`).
- Output video metadata is collected with `ffprobe` into `probe-<scenario>.json` (codec, width, height, FPS, bitrate, duration).
- Real FPS / dropped frames require PresentMon (`present_timestamp`); when it is not installed the report marks them `NOT_MEASURED` instead of estimating.

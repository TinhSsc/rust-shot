# Recording / Pause

Functions: **Quay video 1080p 30 FPS**, **1080p 60 FPS**, **4K 60 FPS**, **Tạm dừng quay / Pause recording**.

- The sampler sums Rust Shot **and child FFmpeg** (`ffmpeg_count`, `child_cpu_pct`, `child_private_mb`).
- `ffprobe` records codec, resolution, real FPS, bitrate and duration of the output video.
- Real present FPS / dropped present frames require PresentMon; when unavailable they are `NOT_MEASURED`.

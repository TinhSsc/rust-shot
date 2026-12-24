# Rust Shot Performance Benchmark

A standalone benchmark suite that measures Rust Shot's main functions on a real
Windows desktop. It is separate from the app code, never changes app logic, and
the sampler is read-only: it reads OS counters, process metadata and ffprobe
output. It never injects input, touches the clipboard or captures the screen.

## What is measured

- **Process tree:** Rust Shot plus every child process (including `ffmpeg.exe`),
  so recording and export numbers include the encoder.
- **CPU:** average and maximum, in percent of one logical core (max 100% per
  core). Whole-machine percent is `cpu_pct / logical_cpus` and is kept in JSON.
- **RAM:** average and maximum private bytes for the process tree.
- **GPU:** per-process GPU Engine utilization when Windows exposes it; otherwise
  `NOT_MEASURED` (never 0).
- **Time:** startup time (wall clock until the capture bar appears), export
  time (FFmpeg child lifetime), and recording wall time.
- **Processing speed / FPS:** ffprobe metadata for recorded/exported videos —
  codec, resolution, real average FPS, bitrate, duration. Real present FPS and
  dropped present frames require PresentMon; when it is unavailable they are
  `NOT_MEASURED`.

## Main functions

| Function | ID | Focus |
| --- | --- | --- |
| Startup | `startup` | CPU, RAM, startup time |
| Background (tray) | `hidden_idle` | CPU, RAM |
| Open UI | `toolbar_open` | CPU, RAM |
| Select region | `region_select` | CPU, RAM, GPU |
| Screenshot | `screenshot` | CPU, RAM, time |
| Record 1080p 30 FPS | `record_1080p30` | CPU, RAM, GPU, ffprobe |
| Record 1080p 60 FPS | `record_1080p60` | CPU, RAM, GPU, ffprobe |
| Record 4K 60 FPS | `record_4k60` | CPU, RAM, GPU, ffprobe |
| Pause recording | `record_paused` | CPU, RAM, GPU |
| Export video | `export_video` | CPU, RAM, GPU, time, ffprobe |
| After completion | `after_complete` | CPU, RAM (resource release) |

## Run

From the repository root (Windows PowerShell 5.1):

```powershell
# All 11 functions: one Enter per function; sampling auto-stops after a few seconds
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1

# Startup: close Rust Shot first; -Launch opens it and measures startup time
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Launch -Scenario startup

# One function
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Scenario hidden_idle

# Non-interactive smoke run
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -AutoSeconds 10 -Scenario hidden_idle
```

How it works:
- The runner attaches to the running Rust Shot process, or launches `-Exe`
  (default `dist/latest/rust-shot.exe`) when startup is measured.
- For each function: press Enter to start sampling, perform the function, then
  sampling auto-stops (press Enter to stop earlier).
- `export_video` stops automatically ~5 s after the FFmpeg child exits.
- Output videos are probed automatically with `ffprobe` (bundled
  `packaging/ffmpeg/ffprobe.exe` or PATH).

## Output

```text
benchmarks/results/<timestamp>/
├── meta.json        # machine, screen, app sha256, commit, interval, startup
├── perf-<id>-*.csv  # per-sample raw counters
├── perf-<id>-*.json # per-function summary
├── probe-<id>.json  # ffprobe metadata for recorded/exported videos
├── summary.json     # machine-readable result
└── summary.md       # README-ready table
```

The committed baseline is in `benchmarks/results/2026-12-24-baseline/`.
Values marked `NOT_MEASURED` were not observed or unavailable on that machine
and are never estimated. For comparable results, use the Release EXE on the
same machine with no compile/recording workload running during sampling.

## External tools that complement this suite

| Tool | Use |
| --- | --- |
| PresentMon | Real FPS, frame pacing, present latency |
| WPR / xperf / PerfView | Deep CPU/GPU/RAM/disk ETW traces |
| Process Explorer | Visual check of Rust Shot + FFmpeg tree, GDI/threads |
| Performance Monitor | Long-running counter logs |
| ffprobe | Codec, resolution, FPS, bitrate, duration of outputs |

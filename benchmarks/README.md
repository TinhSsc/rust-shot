# Rust Shot Performance Benchmark

A standalone benchmark suite that measures Rust Shot on a real Windows desktop.
It lives outside the application code and never changes app logic. The sampler
is read-only: it reads OS counters, process metadata and ffprobe output. It
never injects input, touches the clipboard or captures the screen.

## What is measured

- **Scope:** the whole process tree starting from `rust-shot.exe`, including
  child processes such as `ffmpeg.exe` (`child_count`, `ffmpeg_count`,
  `child_cpu_pct`, `child_private_mb`). Recording and export resource use
  therefore includes the encoder.
- **CPU:** `cpu_pct` is percent of one logical core (Windows Process counter
  convention, max 100% per core); `cpu_machine_pct` divides by logical CPUs.
- **RAM:** private bytes (`private_mb`) and working set (`ws_mb`) for the
  whole tree.
- **GDI / USER objects:** `GetGuiResources` per process, summed.
- **Handles / threads:** summed per process.
- **I/O:** cumulative read/write bytes per sample interval (`io_read_kb_s`,
  `io_write_kb_s`).
- **GPU:** per-process `GPU Engine\\Utilization Percentage` when Windows
  exposes it for the PID. Otherwise it is reported as `NOT_MEASURED`, never 0.
- **Video output:** `ffprobe` metadata (codec, resolution, FPS, bitrate,
  duration) for recorded and exported files.
- **Startup:** wall time from `Start-Process` until the capture bar window is
  visible (only when no other Rust Shot instance is running and `-Launch` is
  used).

Real FPS and dropped frames need PresentMon (`present_timestamp`). When
PresentMon is not installed, those metrics are reported as `NOT_MEASURED`.
They are never estimated from closure time.

## Layout

```text
benchmarks/
├── run.ps1                  # guided benchmark runner (14 scenarios)
├── measure.ps1              # core process-tree sampler (CSV + JSON)
├── summarize.ps1            # aggregates results into summary.json / summary.md
├── scenarios/
│   ├── scenarios.json       # single source of scenario definitions
│   ├── startup.md
│   ├── idle.md
│   ├── screenshot.md
│   ├── recording.md
│   ├── export.md
│   └── endurance.md
├── results/
│   └── <timestamp>/
│       ├── meta.json        # machine, app sha256, commit, conditions
│       ├── perf-<id>-*.csv
│       ├── perf-<id>-*.json
│       ├── probe-<id>.json
│       ├── summary.json
│       └── summary.md
└── README.md
```

## Run

From the repository root on Windows PowerShell 5.1:

```powershell
# Guided session: press Enter to start/stop sampling for each scenario
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1

# One scenario, attach to the running app
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Scenario hidden_idle

# Measure startup (close Rust Shot first; single-instance would otherwise attach)
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Launch -Scenario startup

# Non-interactive smoke run (e.g. CI), fixed seconds per scenario
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -AutoSeconds 10 -Scenario hidden_idle
```

Standalone sampler (no prompts):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/measure.ps1 -State hidden_idle -Seconds 30 -IntervalMs 500 -OutDir benchmarks/results/manual
```

## Scenarios

| ID | State | Focus |
| --- | --- | --- |
| `startup` | App start | CPU, RAM, startup time |
| `toolbar_open` | Capture bar visible | CPU, RAM, GPU |
| `hidden_idle` | Tray, waiting for hotkey | CPU, RAM |
| `region_drag` | Dragging selection | CPU, RAM, GPU |
| `screenshot_1080p` | Screenshot 1080p | CPU, RAM, time |
| `screenshot_4k` | Screenshot 4K | CPU, RAM, time |
| `record_1080p30` | Record 1080p 30 FPS | CPU, RAM, GPU, ffprobe |
| `record_1080p60` | Record 1080p 60 FPS | CPU, RAM, GPU, ffprobe |
| `record_4k60` | Record 4K 60 FPS | CPU, RAM, GPU, ffprobe |
| `record_paused` | Paused recording | CPU, RAM, GPU |
| `export_single` | Export one video | CPU, RAM, GPU, time, ffprobe |
| `export_triple` | Export three videos | CPU, RAM, GPU, time, ffprobe |
| `endurance_60m` | 60-minute recording (or stated shorter run) | Leak check: RAM, GDI, handles, CPU drift |
| `after_complete` | After session ended | Resource release |

## Results

Committed results live under `benchmarks/results/` with `meta.json`,
raw per-scenario CSV/JSON, ffprobe JSON and generated `summary.md`.

- `NOT_MEASURED`: metric was not observed or unavailable; never estimated.
- `SKIP`: scenario intentionally skipped (e.g. PresentMon missing, no GPU counter).
- Conditions that matter: same machine, Release EXE, no compile/recording workload
  running alongside the measurement, encoder/codec as reported by ffprobe.

## External tools that complement this suite

| Tool | Use |
| --- | --- |
| PresentMon | Real FPS, frame pacing, present latency |
| WPR / xperf / PerfView | Deep CPU/GPU/RAM/disk ETW traces |
| Process Explorer | Visual tree check of Rust Shot + FFmpeg, GDI/threads |
| Performance Monitor | Long-running counter logs |
| ffprobe | Codec, resolution, FPS, bitrate, duration of outputs |

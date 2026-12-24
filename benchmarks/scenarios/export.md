# Export

Scenarios: `export_single` (one output), `export_triple` (three simultaneous outputs).

- Start sampling before the encode/export begins and stop after the last output is saved.
- `ffprobe` records each output's codec, resolution, FPS, bitrate and duration.
- Export wall time is taken from the sampler window + app notice; exact encode-only time is `NOT_MEASURED` unless logged by the app.

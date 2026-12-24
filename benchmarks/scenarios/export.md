# Export video

Function: **Xuất video / Export video**.

- Start sampling, stop/save the recording; the sampler auto-stops ~5 s after the FFmpeg child exits.
- Export time comes from the FFmpeg child lifetime (`child_wall_ms`); `ffprobe` records each output.

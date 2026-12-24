# Startup

Measure cold/warm start time and first-frame RAM/CPU.

- Close any running Rust Shot instance first (single-instance will activate it instead of starting).
- Run: `powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Launch -Scenario startup`
- Startup time = wall clock from `Start-Process` until the capture bar window is visible.
- If attaching to an already running app, startup is reported as `NOT_MEASURED`.

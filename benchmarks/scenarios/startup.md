# Startup

Function: **Khởi động ứng dụng / Startup**.

- Close Rust Shot first (single-instance would attach to the existing app instead of starting fresh).
- Run: `powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Launch -Scenario startup`
- Startup time = wall clock from `Start-Process` until the capture bar window is visible.

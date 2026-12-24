# Rust Shot Performance

Run `2026-12-24-baseline` | 2026-12-24T22:54:43.8546690+07:00 | Microsoft Windows 11 Home Single Language 10.0.26300 | 13th Gen Intel(R) Core(TM) i5-13420H (12 logical CPUs) | 16087.7 MB RAM | 1536x864

App: `C:\Users\ADMIN\AppData\Local\rust-shot\current\rust-shot.exe` | SHA-256 `ae1e92fcdab0a752815065fd43bb8693ed2c0c93526c17482e5fba5e8a63a1e8` | commit `c53d7555e6de3b45e060fc91aa41ca572ea360d5`

CPU is % of one logical core (whole-machine % = divide by logical CPUs). RAM is private bytes for the process tree (Rust Shot + child FFmpeg). Values marked NOT_MEASURED were not observed or unavailable; they are never estimated.

| Function | CPU avg / max (% core) | RAM avg / max (MB) | GPU avg / max (%) | Time | Notes |
|---|---:|---:|---:|---:|---|
| Startup | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Background (tray) | 62.81 / 93.14 | 65.96 / 65.96 | NOT_MEASURED | - | GPU not exposed |
| Open UI | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Select region | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Screenshot | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Record 1080p 30 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Record 1080p 60 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Record 4K 60 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Pause recording | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| Export video | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |
| After completion | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | not measured |


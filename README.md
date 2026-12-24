<div align="center">

<img src="assets/rust-shot-v2.png" alt="Rust Shot logo" width="128" height="128">

# Rust Shot

Capture screenshots and record your screen on Windows.

![Beta](https://img.shields.io/badge/status-beta-orange?style=flat)
![Windows](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-blue?style=flat)
![License](https://img.shields.io/badge/license-GPL--3.0--only-green?style=flat)

[Install Beta](https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller) · [User Guide](docs/user-guide.md) · [Watch Tutorial](https://tinhssc.github.io/rust-shot/media/tutorial.mp4) · [Website](https://tinhssc.github.io/rust-shot/)

</div>

[![Watch Rust Shot capture a screenshot and select a video area](docs/media/tutorial-poster.png)](https://tinhssc.github.io/rust-shot/media/tutorial.mp4)

Rust Shot installs as a signed x64 MSIX package managed by Windows App Installer. Use the capture bar to select a region, save a screenshot or record a video. Reopen the bar from the Windows notification area.

## Features

- Capture an area, window or screen as PNG, JPEG or WebP.
- Copy screenshots to the clipboard and access recent files.
- Record a selected area, pause or resume, and save the result.
- Customize save locations and keyboard shortcuts.

## Getting Started

1. Open the Windows App Installer feed [RustShot-beta.appinstaller](https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller), review the publisher and choose **Install**. Windows manages updates in the background. The release also provides a Velopack `Setup.exe` and a portable ZIP; all three builds share the same **Update** panel. After an upgrade, the panel opens once on the next visible launch. [Release downloads](https://github.com/TinhSsc/rust-shot/releases)
2. Launch **Rust Shot** from Start.
3. Choose **Photo**, drag around an area and release to capture with the default settings.
4. Open **Save locations** to find the screenshot folder.

## Requirements

Use 64-bit Windows 10 version 1809 or later, or Windows 11. Install through Windows App Installer. Screen recording uses FFmpeg. Check its setup and encoder options in the [user guide](docs/user-guide.md#set-up-recording). The beta and current source can differ.

## Development

GitHub Actions is the main verification environment. Pushes and pull requests run formatting, Clippy, unit tests and the synthetic performance harness on Windows, then upload the release `rust-shot.exe` as a workflow artifact in the [Actions](https://github.com/TinhSsc/rust-shot/actions) tab. Pushes to `master` also run the Release workflow, which automatically increments the beta package version, publishes the signed MSIX and standalone EXE, and updates the beta update feed. Version tags and manual dispatch are also supported.

## Performance

Measured on a real Windows desktop with the standalone benchmark suite in [`benchmarks/`](benchmarks/README.md). Numbers cover the whole process tree (Rust Shot plus child FFmpeg processes). CPU is percent of one logical core; RAM is private bytes.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1
```

Latest committed baseline: [`benchmarks/results/2026-12-24-baseline/summary.md`](benchmarks/results/2026-12-24-baseline/summary.md).

| Function | CPU avg / max (% core) | RAM avg / max (MB) | GPU avg / max (%) | Time |
|---|---:|---:|---:|---:|
| Startup | NOT_MEASURED | NOT_MEASURED | - | NOT_MEASURED |
| Background (tray) | 62.81 / 93.14 | 65.96 / 65.96 | NOT_MEASURED | - |
| Open UI | NOT_MEASURED | NOT_MEASURED | - | - |
| Select region | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | - |
| Screenshot | NOT_MEASURED | NOT_MEASURED | - | NOT_MEASURED |
| Record 1080p 30 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | - |
| Record 1080p 60 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | - |
| Record 4K 60 FPS | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | - |
| Pause recording | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | - |
| Export video | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED |
| After completion | NOT_MEASURED | NOT_MEASURED | - | - |

Baseline conditions: Windows 11 Home 10.0.26300, Intel Core i5-13420H (12 logical CPUs), 16 GB RAM, 1536x864 display, `rust-shot.exe` SHA-256 `ae1e92fcdab0a752815065fd43bb8693ed2c0c93526c17482e5fba5e8a63a1e8`, 18 samples at 500 ms for Background (tray). Recording and export rows include FFmpeg when measured. `NOT_MEASURED` means not yet observed or not exposed by Windows/PresentMon; no value is estimated. Run `benchmarks/run.ps1 -Launch` after closing Rust Shot to fill in startup, then the other functions in the same guided session.

## Support

[![Support Rust Shot on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/V7V51VQORX)

See the guide for help with the tray, saved files, shortcuts and FFmpeg. [Troubleshooting](docs/user-guide.md#troubleshooting) · [Issue Tracker](https://github.com/TinhSsc/rust-shot/issues)

## License

Copyright (c) 2026 rust-shot contributors. The current source uses GPL-3.0-only. [License](LICENSE)

## Credits

The interface uses icons from Lucide and Lucide Animated. [Icon Sources and Licenses](assets/icons/README.md)

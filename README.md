<div align="center">

# rust-shot

**Fast, lightweight screenshot and screen recording for Windows.**

![Version](https://img.shields.io/badge/version-0.3.0-blue?style=flat)
![Stage](https://img.shields.io/badge/stage-beta-orange?style=flat)
![CI](https://github.com/TinhSsc/rust-shot/actions/workflows/ci.yml/badge.svg)
![Release](https://github.com/TinhSsc/rust-shot/actions/workflows/release.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT-green?style=flat)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?style=flat&logo=windows&logoColor=white)
![Languages](https://img.shields.io/badge/languages-Vietnamese%20%7C%20English-e8590c?style=flat)

[User guide](docs/huong-dan.md)

</div>

> **Beta notice:** rust-shot is still in beta. Features, configuration format, and release artifacts may change without notice. Use the [Releases page](https://github.com/TinhSsc/rust-shot/releases) for the latest beta build.

## About

rust-shot is a screenshot and screen recording tool for Windows 10 and Windows 11, inspired by Snipping Tool. One control bar handles both jobs: open the app, drag over any region, and capture a photo or record a video in a single step. It remembers the mode, position and selection you used last, runs entirely on your machine, and speaks Vietnamese and English.

## Features

### Capture

- Capture on release: drag in any direction and let go to save immediately, or turn capture-on-release off to fine-tune the region first; keyboard selection is supported.
- Grab the whole desktop, a single monitor (hidden when there is only one), or the visible area of a window.
- Save photos as PNG, JPG, or WebP with adjustable quality, automatic save and clipboard copy protected from Windows clipboard history and cloud sync.
- Take a photo while recording without interrupting the session; the video keeps its original region.

### Record

- Record a region or a screen source to MP4 at 30 or 60 fps, with pause and resume at any time.
- Count only real recording time on the timer, and optionally show the cursor or a countdown.
- Produce up to three independent outputs from one recording: different aspect ratios, sizes, frame rates, codecs, or destinations for YouTube, TikTok, or archiving; Automatic mode picks simultaneous or record-then-export, and multi-region drafts support separate, merged, or both.
- Stay out of the shot: the control bar shrinks to a red dot and timer while recording, and Windows is asked to exclude the bar and overlay from the capture.

### Files and Personalization

- Browse captures in a built-in file manager with thumbnails, modified times, sizes, and photo or video filters.
- Open, copy, forget, or delete files (Recycle Bin first, explicit permanent delete confirmation); template-based names add -2, -3 instead of overwriting.
- Seven settings pages with accent-insensitive search, collapsible sidebar, advanced groups and confirmed resets; four motion levels, notification queue with bell, configurable sounds, keep-source policy, session manifests and safe config backups.
- Switch between Vietnamese and English, light or dark appearance, and restore the control bar from the tray icon or global shortcuts.

## Getting Started

rust-shot is a single portable executable for Windows, with no installer and no account.

1. Download `rust-shot-v*-beta-win64.zip` from [GitHub Releases](https://github.com/TinhSsc/rust-shot/releases), extract `rust-shot.exe`, and copy it to any folder you like.
2. Double-click `rust-shot.exe`. On first launch it opens in Photo mode and shows the region-selection overlay.
3. Drag to pick a region, then release to capture. Switch to Video and press the red round button to start recording; press the red square button to stop and save.
4. To record video, install FFmpeg with the libx264 encoder and add it to PATH, or place `ffmpeg.exe` in the same folder as `rust-shot.exe`.

Photos are saved by default to a rust-shot folder under Pictures, and videos to one under Videos; each can point to a different folder in Settings. Left-click the tray icon to restore the control bar, right-click for quick capture, record, pause, stop, or quit.

## Supported Platforms and Requirements

- Windows 10 or Windows 11.
- Photo capture uses Windows directly; video recording requires FFmpeg with the libx264 encoder in PATH or next to the app. Releases do not bundle FFmpeg.
- Interface languages: Vietnamese and English. The app follows the Windows light or dark theme.

## Support

- Read the [User guide](docs/huong-dan.md) for capture, recording, and troubleshooting tips.
- Report bugs or send feedback through the repository Issues page.

### FAQ

**Is rust-shot free?**
Yes. The app runs locally with no account, no paid plans, and no ads.

**Does it record audio?**
No. The current version does not record audio.

**Will the control bar appear in my video?**
The app asks Windows to exclude the bar and overlay from captured content. If Windows does not support it, the bar hides itself while recording; you can still use the tray menu or enabled shortcuts.

**Will existing files be overwritten?**
No. rust-shot refuses to overwrite files with the same name, so existing files stay intact.

## License

rust-shot is released under the [MIT License](LICENSE).

## Credits

- Interface icons use line art from [Lucide Animated](https://lucide-animated.com/) and [Lucide](https://lucide.dev/); sources and licenses are listed in [assets/icons/README.md](assets/icons/README.md).

<div align="center">

*Made with Rust for Windows.*

</div>

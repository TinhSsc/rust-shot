# Rust Shot User Guide

[Install](#install-and-start) · [Capture](#take-your-first-screenshot) · [Save and Copy](#save-and-copy) · [Record](#record-your-screen) · [Troubleshooting](#troubleshooting)

[![Watch the illustrated Rust Shot tutorial](media/tutorial-poster.png)](media/tutorial.mp4)

[Download the Video](media/tutorial.mp4) · [English Captions](media/tutorial.en.vtt)

The tutorial uses sample content and simulated capture states rendered from the current source. The downloadable beta can differ.

## Install and Start

1. Open [RustShot-beta.appinstaller](https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller) on 64-bit Windows 10 version 1809 or later, or Windows 11. Review the publisher and choose **Install** in Windows App Installer. Windows keeps the app updated in the background; the app's **About** page links to the same channel feed. A Velopack `Setup.exe` and a portable ZIP are also published; the **Update** panel shows the correct action for each build.
2. Launch **Rust Shot** from Start. If the capture bar is hidden, click the Rust Shot icon in the notification area or its overflow menu. After a version upgrade, the **Update** panel opens once on the next visible launch; notification cards also have a **View** action.
3. Open the gear menu, choose Settings and find the language selector to switch between Vietnamese and English.
4. Enable startup in general settings if you want Windows to start the app at sign-in. Hiding the bar leaves the app in the tray. Use **Quit** to exit.
5. To remove an installed build, open the **Update** panel and choose **Uninstall**; Windows uninstall settings open for MSIX and Setup. Portable builds are not registered for uninstall, so delete the app folder instead.

## Take Your First Screenshot

Choose **Photo**, select an area and drag over the content. Release the mouse to capture with the default settings. If capture on release is off, adjust the region and choose **Capture**. Use Esc to cancel.

![Illustrated screenshot selection](media/capture.webp)

Use the scope menu for a window, full screen, a previous selection or a monitor when available. In keyboard selection, use arrows to move, Space to set the starting corner, Tab to switch adjustments and Enter to confirm.

## Save and Copy

Check the result notice, then use **Save locations** to find the screenshot folder or **Show last file** when available. Automatic save and clipboard copying are separate settings. If both are off, the unsaved result gives you a chance to save or copy before discarding it. Clipboard protection limits Windows clipboard history and syncing.

PNG preserves transparency. JPEG offers adjustable quality with an opaque background. WebP is another option when your destination supports it.

![Illustrated screenshot result and save locations](media/save-copy.webp)

## Set Up Recording

Add FFmpeg to `PATH`; the installed MSIX program folder is not writable. For the H.264 software encoding example, confirm that `ffmpeg -encoders` lists `libx264`. Start with one MP4 output in a writable folder. [FFmpeg Downloads](https://ffmpeg.org/download.html)

## Record Your Screen

1. Switch to **Video**, select the recording area and choose **Record**.
2. Look for the recording indicator. Use **Pause** and **Resume** as needed.
3. Choose **Stop and save**. Wait for saving to finish, then use **Save locations** to find the file.

![Illustrated recording controls](media/record.webp)

Hiding the bar can leave a recording active. Use the tray menu to reopen it or stop recording. The current app records video without microphone or system audio. App notification sounds are separate.

## Configure Video Outputs

In recording settings, open export configuration. Choose one preset, check the size, frame rate, encoder and folder, then inspect the preview. MP4, MKV and WebM offer different encoder choices. For multiple regions, review separate and combined layouts. A single combined layout with one destination creates one output. The current configuration supports up to three outputs. Start with automatic export mode.

![Illustrated output setup](media/export.webp)

If an export fails, fix the reported cause and use **Retry** if offered. Keep any source and session files until the required outputs play. Review incomplete session alerts before moving files. Source retention is configurable in advanced recording settings.

## Keyboard Shortcuts

Check **Shortcuts** for enabled bindings and conflicts.

| Action | Default |
| --- | --- |
| Take a Screenshot | Ctrl+Shift+S |
| Record Video | Ctrl+Shift+R |
| Pause or Resume | Ctrl+Shift+P |
| Show Capture Bar | Ctrl+Shift+Space |
| Stop and Save | Unassigned |

With the capture bar focused, use 1 for Photo, 2 for Video, Enter to start and Esc to close the current layer or hide the bar.

## Settings, Files and Privacy

Use Settings to search for language, theme, font, motion, shortcuts and save locations. Review the confirmation before restoring defaults. The bar shows recent notifications and results.

Set separate destinations for screenshots and recordings. If a name is already taken, the app selects a different name. Removing an item from history leaves the file in place. Review the confirmation before permanent deletion. Keep the preferences backup if you need to recover settings, and review captured content before sharing.

## Troubleshooting

| Symptom | What to Check |
| --- | --- |
| Capture Bar Is Hidden | Click the tray icon or use the enabled show shortcut. |
| Screenshot Is Missing | Check save locations, automatic saving and the result notice. |
| Paste Fails | Check copying settings and try an app that accepts images. |
| Recording Fails to Start | Check FFmpeg discovery and use one MP4 with an available H.264 encoder. |
| Video Has No Sound | The current app records video without audio. |
| Output Fails to Save | Check available disk space, folder permissions and the result notice. |
| Shortcut Does Nothing | Check whether it is enabled or already assigned elsewhere. |
| Settings Cannot Be Saved | Check write permissions and use Retry if offered. |

Include the app version, Windows version and reproduction steps when reporting a problem. Remove private information from attachments. [Issue Tracker](https://github.com/TinhSsc/rust-shot/issues)

## Tutorial Transcript

1. Open the capture bar and choose Photo.
2. Drag over a sample area. Release to capture.
3. Check the result. Open Save locations to find the screenshot.
4. For recording, place FFmpeg beside the app or add it to PATH.
5. Switch to Video, select an area and choose Record.
6. Use Pause and Resume when needed.
7. Choose Stop and save. Wait for the file to finish saving.
8. See this guide for shortcuts, export options and troubleshooting.

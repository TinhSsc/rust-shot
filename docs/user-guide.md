# Rust Shot User Guide

[Install](#install-and-start) · [Capture](#take-your-first-screenshot) · [Save and Copy](#save-and-copy) · [Record](#record-your-screen) · [Audio](#audio) · [Troubleshooting](#troubleshooting)

[![Watch the Rust Shot tutorial](media/tutorial-poster.png)](media/tutorial.mp4)

[Download the Video](media/tutorial.mp4) · [English Captions](media/tutorial.en.vtt)

The tutorial uses sample content rendered from the current source. The downloadable beta can differ.

## Install and Start

1. Open [RustShot-beta.appinstaller](https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller) on 64-bit Windows 10 version 1809 or later, or Windows 11. Review the publisher and choose **Install** in Windows App Installer. Windows keeps the app updated in the background. A Velopack `Setup.exe` and a portable ZIP are also published in [Releases](https://github.com/TinhSsc/rust-shot/releases); all three builds share the same **Update** panel, which shows the correct action for each build.
2. Launch **Rust Shot** from Start. If the capture bar is hidden, click the Rust Shot icon in the notification area or its overflow menu. After a version upgrade, the **Update** panel opens once on the next visible launch; notification cards also have a **View** action.
3. The first launch offers a **Set up shortcuts** step. Click a combination to change it; conflicting Windows shortcuts offer to replace or let you enter another key.
4. Open the gear menu, choose Settings and find the language selector to switch between Vietnamese and English.
5. Enable startup in general settings if you want Windows to start the app at sign-in. Hiding the bar leaves the app in the tray. Use **Quit** to exit.
6. To remove an installed build, open the **Update** panel and choose **Uninstall**; Windows uninstall settings open for MSIX and Setup builds. Portable builds are not registered for uninstall, so delete the app folder instead.

## Take Your First Screenshot

Choose **Photo**, select an area and drag over the content. Release the mouse to capture with the default settings. If capture on release is off, adjust the region and choose **Capture**. Use Esc to cancel.

![Selecting a screenshot area](media/photo-demo.webp)

Use the scope menu for a window, full screen, a previous selection or a monitor when available. In keyboard selection, use arrows to move, Space to set the starting corner, Tab to switch adjustments and Enter to confirm.

To keep the Rust Shot bar and selection area in the frame, turn on **Show app in captures** under Settings → General → Advanced. It is off by default.

## Save and Copy

Check the result notice, then use **Save locations** to find the screenshot folder or **Show last file** when available. Automatic save and clipboard copying are separate settings. If both are off, the unsaved result gives you a chance to save or copy before discarding it. Clipboard protection limits Windows clipboard history and syncing.

PNG preserves transparency. JPEG offers adjustable quality with an opaque background. WebP is another option when your destination supports it.

![Screenshot saved by Rust Shot](media/screenshot-result.png)

## Set Up Recording

Rust Shot prepares FFmpeg automatically in the background — you do not need to install it, edit `PATH` or confirm a download. The first time you record, the app may show **Preparing video recording** with progress; you can still take screenshots while it finishes. When it completes, record straight away without restarting.

To use your own build instead, open Settings → About → FFmpeg, enter or browse to the folder holding `ffmpeg.exe`, and confirm. You can also see which copy is in use, remove the copy Rust Shot installed, or reinstall it there. Rust Shot does not modify your `PATH` or other FFmpeg installations.

## Record Your Screen

1. Switch to **Video**, select the recording area and choose **Record**.
2. Look for the recording indicator. Use **Pause** and **Resume** as needed.
3. Choose **Stop and save**. Wait for saving to finish, then use **Save locations** to find the file.

![Selecting a video area](media/video-area-demo.webp)

Hiding the bar can leave a recording active. Use the tray menu to reopen it or stop recording. Recording works without audio unless you enable microphone or system audio in the audio settings. App notification sounds are separate from the recorded track.

## Audio

Microphone and system audio are independent toggles and are both off by default.

1. Open the **Audio** panel from the bar for quick microphone and system audio toggles and volume, or open **Audio settings** to pick devices, split tracks and run test clips.
2. Enable **Microphone**, **System audio**, or both. Pick the input and output devices and adjust each level.
3. Optionally enable **Split audio tracks** to save microphone and system audio as separate tracks in the video.
4. Use **Test microphone** or **Test audio** to record a clip of up to 10 seconds, then play it back before recording for real.

If a device disappears or permission is denied, pick another device or turn that source off before recording.

## Configure Video Outputs

In recording settings, open export configuration. Choose a template or add outputs, then check the size, frame rate, encoder and folder. MP4, MKV and WebM offer different encoder choices. You can export up to three outputs from one recording, including platform templates such as YouTube, TikTok and square, or a template that saves one take in three formats. Review the preview and estimated size before applying.

Start with automatic export mode. If an export fails, fix the reported cause and use **Retry** if offered. Keep any source and session files until the required outputs play. Review incomplete session alerts before moving files. Source retention is configurable in advanced recording settings.

## Keyboard Shortcuts

Check **Shortcuts** for enabled bindings and conflicts. On first launch, the shortcut setup tab lets you choose bindings before using the app.

| Action | Default |
| --- | --- |
| Take a Screenshot | Ctrl+Shift+S |
| Record Video | Ctrl+Shift+R |
| Pause or Resume | Ctrl+Shift+P |
| Show Capture Bar | Ctrl+Shift+Space |
| Stop and Save | Unassigned |

With the capture bar focused, use 1 for Photo, 2 for Video, Enter to start and Esc to close the current layer or hide the bar.

## Settings, Files and Privacy

Use Settings to search for language, theme, font, motion, shortcuts, audio and save locations. Eleven themes are available — Follow Windows, Light, Dark, Midnight, Sepia, Forest, High contrast, Ember, Ocean, Mono and Blush — along with six fonts. Review the confirmation before restoring defaults; files, running sessions and personal templates are kept.

Set separate destinations for screenshots and recordings. If a name is already taken, the app selects a different name. Removing an item from history leaves the file in place. Review the confirmation before permanent deletion. Keep the preferences backup if you need to recover settings, and review captured content before sharing.

## Troubleshooting

| Symptom | What to Check |
| --- | --- |
| Capture Bar Is Hidden | Click the tray icon or use the enabled show shortcut. |
| Screenshot Is Missing | Check save locations, automatic saving and the result notice. |
| Paste Fails | Check copying settings and try an app that accepts images. |
| Recording Fails to Start | Wait for FFmpeg preparation to finish, then check the encoder and use one MP4 with an available H.264 encoder. |
| FFmpeg Could Not Be Prepared | Check your connection and choose **Try again**; or point to your own `ffmpeg.exe` under Settings → About → FFmpeg. |
| Video Has No Sound | Microphone and system audio are off by default. Enable the source you need, check the device, and use the test recording. |
| Output Fails to Save | Check available disk space, folder permissions and the result notice. |
| Shortcut Does Nothing | Check whether it is enabled or already assigned elsewhere. |
| Settings Cannot Be Saved | Check write permissions and use Retry if offered. |

Include the app version, Windows version and reproduction steps when reporting a problem. Remove private information from attachments. [Issue Tracker](https://github.com/TinhSsc/rust-shot/issues)

## Tutorial Transcript

1. Rust Shot opens in Photo mode.
2. Drag around the notes to save the screenshot.
3. Switch to Video and select the recording area.

use super::*;
use crate::core::ffmpeg;
use crate::ui::toolbar::{Command, Panel};

impl App {
    /// Handles the FFmpeg maintenance commands from the About page.
    pub(super) fn ffmpeg_command(&mut self, c: Command) {
        match c {
            Command::FfmpegRemove => self.ffmpeg_remove(),
            Command::FfmpegReinstall => self.ffmpeg_reinstall(),
            Command::FfmpegUseCustom => self.ffmpeg_use_custom(),
            Command::FfmpegClearCustom => {
                ffmpeg::clear_custom();
                self.ffmpeg_notice();
            }
            Command::FfmpegPickPath => self.ffmpeg_pick_path(),
            _ => {}
        }
    }

    fn ffmpeg_remove(&mut self) {
        let t = self.bar.prefs.lang.text();
        match ffmpeg::remove_installed() {
            Ok(()) => {}
            Err(e) => self.error(format!("{} · {}", t.ffmpeg_remove_failed, e.code())),
        }
    }

    fn ffmpeg_reinstall(&mut self) {
        let t = self.bar.prefs.lang.text();
        match ffmpeg::reinstall() {
            Ok(()) => self.ffmpeg_notice(),
            Err(e) => self.error(format!("{} · {}", t.ffmpeg_reinstall_failed, e.code())),
        }
    }

    fn ffmpeg_use_custom(&mut self) {
        let t = self.bar.prefs.lang.text();
        let input = self.bar.ffmpeg_path.trim().trim_matches('"').to_owned();
        if input.is_empty() {
            self.error(t.ffmpeg_custom_empty.to_owned());
            return;
        }
        match ffmpeg::set_custom(std::path::Path::new(&input)) {
            Ok(info) => {
                self.bar.ffmpeg_path = info.dir.display().to_string();
                self.notice(
                    t.ffmpeg_custom_ok.to_owned(),
                    info.dir.display().to_string(),
                    false,
                    None,
                    None,
                );
            }
            Err(_) => self.error(t.ffmpeg_custom_invalid.to_owned()),
        }
    }

    fn ffmpeg_pick_path(&mut self) {
        let bus = self.shell.bus.clone();
        let Some((guard, dialog)) = super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
        else {
            return;
        };
        self.bar.panel = Panel::None;
        std::thread::spawn(move || {
            let _guard = guard;
            let picked = dialog
                .clone()
                .add_filter("ffmpeg.exe", &["exe"])
                .pick_file()
                .or_else(|| dialog.pick_folder());
            bus.send(shell::Action::FfmpegPath(picked));
        });
    }
}

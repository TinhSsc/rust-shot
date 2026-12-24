use super::*;
use crate::core::ffmpeg;
use crate::ui::toolbar::{Command, Panel};
use shell::{Action, FfmpegOp};

impl App {
    /// Handles the FFmpeg maintenance commands from the About page.
    /// Blocking work (folder deletion, subprocess probes) runs on a worker so
    /// the UI thread never freezes on a slow or network-backed disk.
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

    pub(super) fn ffmpeg_op_done(&mut self, op: FfmpegOp, result: Result<PathBuf, String>) {
        let t = self.bar.prefs.lang.text();
        match op {
            FfmpegOp::Remove => {
                if let Err(e) = result {
                    self.error(format!("{} · {e}", t.ffmpeg_remove_failed));
                }
            }
            FfmpegOp::Reinstall => match result {
                Ok(_) => self.ffmpeg_notice(),
                Err(e) => self.error(format!("{} · {e}", t.ffmpeg_reinstall_failed)),
            },
            FfmpegOp::UseCustom => match result {
                Ok(dir) => {
                    self.bar.ffmpeg_path = dir.display().to_string();
                    self.notice(
                        t.ffmpeg_custom_ok.to_owned(),
                        dir.display().to_string(),
                        false,
                        None,
                        None,
                    );
                }
                Err(_) => self.error(t.ffmpeg_custom_invalid.to_owned()),
            },
        }
    }

    fn dispatch(
        op: FfmpegOp,
        bus: shell::Bus,
        work: impl FnOnce() -> Result<PathBuf, String> + Send + 'static,
    ) {
        std::thread::spawn(move || {
            let result = work();
            bus.send(Action::FfmpegOpDone(op, result));
        });
    }

    fn ffmpeg_remove(&mut self) {
        let bus = self.shell.bus.clone();
        Self::dispatch(FfmpegOp::Remove, bus, || {
            ffmpeg::remove_installed()
                .map(|_| PathBuf::new())
                .map_err(|e| e.code().to_owned())
        });
    }

    fn ffmpeg_reinstall(&mut self) {
        let bus = self.shell.bus.clone();
        Self::dispatch(FfmpegOp::Reinstall, bus, || {
            ffmpeg::reinstall()
                .map(|_| PathBuf::new())
                .map_err(|e| e.code().to_owned())
        });
    }

    fn ffmpeg_use_custom(&mut self) {
        let input = self.bar.ffmpeg_path.trim().trim_matches('"').to_owned();
        if input.is_empty() {
            self.error(self.bar.prefs.lang.text().ffmpeg_custom_empty.to_owned());
            return;
        }
        let bus = self.shell.bus.clone();
        Self::dispatch(FfmpegOp::UseCustom, bus, move || {
            ffmpeg::set_custom(std::path::Path::new(&input))
                .map(|info| info.dir)
                .map_err(|e| e.code().to_owned())
        });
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

use crate::core::ffmpeg::State as FfmpegState;
use crate::core::ffmpeg::{self, Source};
use crate::ui::toolbar::*;

fn source_label(source: Source, vi: bool) -> &'static str {
    let t = crate::i18n::text(vi);
    match source {
        Source::Packaged => t.ffmpeg_source_packaged,
        Source::Installed => t.ffmpeg_source_installed,
        Source::Path => t.ffmpeg_source_path,
        Source::Custom => t.ffmpeg_source_custom,
    }
}

pub(super) fn block(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    cmd: &mut Option<Command>,
) {
    let info = ffmpeg::info();
    ui.label(RichText::new(status_text(vi)).size(12.).color(pp.muted));
    action_rows(
        ui,
        a,
        vi,
        cmd,
        info.as_ref().is_some_and(|i| i.source == Source::Installed),
    );
    custom_rows(ui, a, pp, vi, cmd);
}

fn status_text(vi: bool) -> String {
    let t = crate::i18n::text(vi);
    let state = ffmpeg::state();
    let info = ffmpeg::info();
    match (&state, &info) {
        (FfmpegState::Ready, Some(info)) => {
            format!("{} · {}", source_label(info.source, vi), info.dir.display())
        }
        (FfmpegState::Ready, None) => t.ffmpeg_source_packaged.to_owned(),
        (FfmpegState::Checking, _) => t.ffmpeg_state_checking.to_owned(),
        (
            FfmpegState::Downloading {
                done,
                total,
                resumed,
            },
            _,
        ) => {
            let pct = total
                .as_ref()
                .copied()
                .filter(|t| *t > 0)
                .map(|t| ((*done as f64 / t as f64) * 100.).round() as u32);
            let base = if *resumed {
                t.ffmpeg_state_resuming
            } else {
                t.ffmpeg_state_downloading
            };
            match pct {
                Some(pct) => format!("{base} · {pct}%"),
                None => base.to_owned(),
            }
        }
        (FfmpegState::Verifying, _) => t.ffmpeg_state_verifying.to_owned(),
        (
            FfmpegState::Installing {
                files_done,
                files_total,
            },
            _,
        ) => format!("{} ({files_done}/{files_total})", t.ffmpeg_state_installing),
        (FfmpegState::Failed { error, resume }, _) => {
            let base = format!(
                "{} · {}",
                t.ffmpeg_state_failed,
                crate::core::ffmpeg::labels::ffmpeg_error(
                    error.clone(),
                    if vi {
                        crate::i18n::Language::Vi
                    } else {
                        crate::i18n::Language::En
                    }
                )
            );
            match error {
                crate::core::ffmpeg::Error::Archive | crate::core::ffmpeg::Error::Incompatible => {
                    format!("{base} · {}", t.ffmpeg_archive_reinstall_hint)
                }
                _ => match resume {
                    Some(n) if *n >= ffmpeg::SIZE => {
                        format!("{base} · {}", t.ffmpeg_resume_cached)
                    }
                    Some(n) => format!(
                        "{base} · {} {:.1} MB",
                        t.ffmpeg_resume_kept,
                        *n as f64 / (1024. * 1024.)
                    ),
                    None => format!("{base} · {}", t.ffmpeg_retry_fresh),
                },
            }
        }
    }
}

fn action_rows(ui: &mut Ui, a: &mut State, vi: bool, cmd: &mut Option<Command>, installed: bool) {
    let t = crate::i18n::text(vi);
    ui.horizontal(|ui| {
        if installed && ui.button(t.ffmpeg_remove).clicked() {
            a.ffmpeg_confirm = Some(1);
        }
        if ui.button(t.ffmpeg_reinstall).clicked() {
            a.ffmpeg_confirm = Some(2);
        }
        if ffmpeg::custom_path().is_some() && ui.button(t.ffmpeg_clear_custom).clicked() {
            *cmd = Some(Command::FfmpegClearCustom);
        }
    });
    if let Some(kind) = a.ffmpeg_confirm {
        let (question, action) = if kind == 1 {
            (t.ffmpeg_confirm_remove, Command::FfmpegRemove)
        } else {
            (t.ffmpeg_confirm_reinstall, Command::FfmpegReinstall)
        };
        ui.label(
            RichText::new(question)
                .size(12.)
                .color(theme::panels(ui).warning),
        );
        ui.horizontal(|ui| {
            if ui.button(t.ffmpeg_confirm_yes).clicked() {
                a.ffmpeg_confirm = None;
                *cmd = Some(action);
            }
            if ui.button(t.cancel).clicked() {
                a.ffmpeg_confirm = None;
            }
        });
    }
}

fn custom_rows(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    cmd: &mut Option<Command>,
) {
    let t = crate::i18n::text(vi);
    ui.add_space(2.);
    ui.label(
        RichText::new(t.ffmpeg_custom_hint)
            .size(11.5)
            .color(pp.muted),
    );
    ui.horizontal(|ui| {
        let browse_w = 72.;
        let edit_w = (ui.available_width() - browse_w - 6.).max(80.);
        ui.add_sized(
            [edit_w, 28.],
            TextEdit::singleline(&mut a.ffmpeg_path).hint_text(t.ffmpeg_custom_placeholder),
        );
        if ui
            .add_sized([browse_w, 28.], Button::new(t.ffmpeg_browse))
            .clicked()
        {
            *cmd = Some(Command::FfmpegPickPath);
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button(t.ffmpeg_use_custom).clicked() {
            *cmd = Some(Command::FfmpegUseCustom);
        }
        if let Some(path) = ffmpeg::custom_path() {
            ui.label(
                RichText::new(format!("{}: {}", t.ffmpeg_custom_active, path.display()))
                    .size(11.)
                    .color(pp.muted),
            );
        }
    });
}

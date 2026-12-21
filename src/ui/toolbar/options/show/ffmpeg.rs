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
    let t = crate::i18n::text(vi);
    ui.label(
        RichText::new(t.ffmpeg_section)
            .size(13.)
            .strong()
            .color(pp.text),
    );
    let state = ffmpeg::state();
    let info = ffmpeg::info();
    let status = match (&state, &info) {
        (FfmpegState::Ready, Some(info)) => {
            format!("{} · {}", source_label(info.source, vi), info.dir.display())
        }
        (FfmpegState::Ready, None) => t.ffmpeg_source_packaged.to_owned(),
        (FfmpegState::Checking, _) => t.ffmpeg_state_checking.to_owned(),
        (FfmpegState::Installing { done, total }, _) => {
            let pct = total
                .as_ref()
                .copied()
                .filter(|t| *t > 0)
                .map(|t| ((*done as f64 / t as f64) * 100.).round() as u32);
            match pct {
                Some(pct) => format!("{} · {pct}%", t.ffmpeg_state_installing),
                None => t.ffmpeg_state_installing.to_owned(),
            }
        }
        (FfmpegState::Failed(_), _) => t.ffmpeg_state_failed.to_owned(),
    };
    ui.label(RichText::new(status).size(12.).color(pp.muted));

    let installed = info.as_ref().is_some_and(|i| i.source == Source::Installed);
    let custom = ffmpeg::custom_path();
    ui.horizontal(|ui| {
        if installed && ui.button(t.ffmpeg_remove).clicked() {
            a.ffmpeg_confirm = Some(1);
        }
        if ui.button(t.ffmpeg_reinstall).clicked() {
            a.ffmpeg_confirm = Some(2);
        }
        if custom.is_some() && ui.button(t.ffmpeg_clear_custom).clicked() {
            *cmd = Some(Command::FfmpegClearCustom);
        }
    });
    if let Some(kind) = a.ffmpeg_confirm {
        let (question, action) = if kind == 1 {
            (t.ffmpeg_confirm_remove, Command::FfmpegRemove)
        } else {
            (t.ffmpeg_confirm_reinstall, Command::FfmpegReinstall)
        };
        ui.label(RichText::new(question).size(12.).color(pp.warning));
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
    ui.separator();
    ui.label(
        RichText::new(t.ffmpeg_custom_hint)
            .size(12.)
            .color(pp.muted),
    );
    ui.horizontal(|ui| {
        ui.add(
            TextEdit::singleline(&mut a.ffmpeg_path)
                .hint_text(t.ffmpeg_custom_placeholder)
                .desired_width(ui.available_width() - 96.)
                .margin(Margin::symmetric(9, 6)),
        );
        if ui.button(t.ffmpeg_browse).clicked() {
            *cmd = Some(Command::FfmpegPickPath);
        }
    });
    ui.horizontal(|ui| {
        if ui.button(t.ffmpeg_use_custom).clicked() {
            *cmd = Some(Command::FfmpegUseCustom);
        }
        if let Some(path) = custom {
            ui.label(
                RichText::new(format!("{}: {}", t.ffmpeg_custom_active, path.display()))
                    .size(11.)
                    .color(pp.muted),
            );
        }
    });
}

use super::super::{anchor, collapsing, combo, scroll_target, slider};
use crate::ui::toolbar::*;

pub(super) fn group_2(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;
    anchor(ui, "video.top", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([90., 28.], Label::new(tr("Tốc độ nguồn", "Source rate")));
            for f in [30, 60] {
                ui.selectable_value(&mut p.video.fps, f, format!("{f} FPS"));
            }
        });
    });
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Quay con trỏ", "Show pointer"),
        p.video.show_cursor,
    ) {
        p.video.show_cursor = !p.video.show_cursor;
    }
    slider(
        ui,
        tr("Đếm ngược", "Countdown"),
        &mut p.video.countdown_secs,
        0..=10,
        " s",
    );
    ui.separator();
    anchor(ui, "video.audio", |ui| {
        ui.label(
            RichText::new(tr(
                "Âm thanh: Chưa hỗ trợ 🔒 — chưa thu được micrô hoặc âm thanh máy tính trong bản này.",
                "Audio: Not supported 🔒 — microphone and system audio are not captured in this build.",
            ))
            .size(12.)
            .color(pp.muted),
        );
    });
    ui.separator();
    anchor(ui, "video.quality", |ui| quality_row(ui, p, vi));
    let count = p.export.applied_outputs().max(1);
    anchor(ui, "video.export", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} · {count} {}",
                tr("Mỗi lần quay", "Per recording"),
                tr("tệp", "file(s)")
            ));
            if ui
                .button(tr("Cấu hình xuất…", "Configure export…"))
                .clicked()
            {
                cmd = Some(Command::OpenExport);
            }
        });
    });
    let resp = collapsing(
        "settings-video-advanced",
        tr("Nâng cao", "Advanced"),
        advanced_open,
    )
    .show(ui, |ui| {
        anchor(ui, "video.keep", |ui| keep_row(ui, p, vi));
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            tr("Nhiều nguồn", "Multiple sources"),
            p.video.multi_source,
        ) {
            p.video.multi_source = !p.video.multi_source;
        }
    });
    scroll_target(ui, "video.advanced", resp.header_response.rect);
    cmd
}

fn quality_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        ui.label(tr("Chất lượng nhanh", "Quick quality"));
        for q in ["saving", "standard", "high", "very-high"] {
            let label = match q {
                "saving" => tr("Tiết kiệm", "Saving"),
                "standard" => tr("Tiêu chuẩn", "Standard"),
                "high" => tr("Cao", "High"),
                _ => tr("Rất cao", "Very high"),
            };
            ui.selectable_value(&mut p.video.quality, q.into(), label);
        }
    });
}

fn keep_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        ui.label(tr("Giữ nguồn sau khi xuất", "Keep source after export"));
        combo("keep-source")
            .selected_text(match p.keep_source {
                crate::settings::preferences::KeepSource::Off => tr("Tắt", "Off"),
                crate::settings::preferences::KeepSource::Day1 => tr("1 ngày", "1 day"),
                crate::settings::preferences::KeepSource::Day7 => tr("7 ngày", "7 days"),
                crate::settings::preferences::KeepSource::Day30 => tr("30 ngày", "30 days"),
                crate::settings::preferences::KeepSource::Manual => tr("Thủ công", "Manual"),
            })
            .width(130.)
            .show_ui(ui, |ui| {
                use crate::settings::preferences::KeepSource::*;
                for (v, label) in [
                    (Off, tr("Tắt", "Off")),
                    (Day1, tr("1 ngày", "1 day")),
                    (Day7, tr("7 ngày", "7 days")),
                    (Day30, tr("30 ngày", "30 days")),
                    (Manual, tr("Thủ công", "Manual")),
                ] {
                    ui.selectable_value(&mut p.keep_source, v, label);
                }
            });
    });
}

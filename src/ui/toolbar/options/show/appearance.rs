use super::super::{anchor, combo};
use crate::ui::toolbar::*;

pub(super) fn group_6(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    anchor(ui, "general.theme", |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Chủ đề", "Theme"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                combo("theme-choice")
                    .selected_text(theme::theme_label(p.theme, vi))
                    .width(170.)
                    .show_ui(ui, |ui| {
                        for id in 0..theme::THEME_COUNT {
                            ui.selectable_value(&mut p.theme, id, theme::theme_label(id, vi));
                        }
                    });
            });
        });
    });
    anchor(ui, "general.font", |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Loại chữ", "Font"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                combo("font-choice")
                    .selected_text(theme::font_label(p.font))
                    .width(150.)
                    .show_ui(ui, |ui| {
                        for id in 0..theme::FONT_COUNT {
                            ui.selectable_value(&mut p.font, id, theme::font_label(id));
                        }
                    });
            });
        });
    });
    anchor(ui, "general.motion", |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Chuyển động", "Motion"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                combo("motion-level")
                    .selected_text(p.motion.label(vi))
                    .width(140.)
                    .show_ui(ui, |ui| {
                        for level in crate::settings::preferences::MotionLevel::all() {
                            ui.selectable_value(&mut p.motion, level, level.label(vi));
                        }
                    });
            });
        });
    });
    if p.motion == crate::settings::preferences::MotionLevel::System
        && !crate::platform::accessibility::animations_enabled()
    {
        ui.label(
            RichText::new(tr(
                "Windows đang tắt hoạt ảnh; chuyển động tạm giảm, lựa chọn đã lưu giữ nguyên.",
                "Windows animations are off; motion is reduced temporarily and your choice is kept.",
            ))
            .size(11.)
            .color(pp.muted),
        );
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tự thu gọn", "Auto collapse"),
        p.auto_fold,
    ) {
        p.auto_fold = !p.auto_fold;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Ghim mở rộng", "Keep expanded"),
        p.pinned,
    ) {
        p.pinned = !p.pinned;
    }
    None
}

pub(super) fn group_7(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Báo hoàn tất", "Success notifications"),
        p.notices,
    ) {
        p.notices = !p.notices;
    }
    if p.notices
        && crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            tr("Ảnh xem trước", "Image preview"),
            p.preview,
        )
    {
        p.preview = !p.preview;
    }
    if p.notices
        && crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            tr("Thanh thời gian", "Time bar"),
            p.notice_bar,
        )
    {
        p.notice_bar = !p.notice_bar;
    }
    if p.notices
        && crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            tr("Gộp thông báo liên tiếp", "Group consecutive"),
            p.notice_group,
        )
    {
        p.notice_group = !p.notice_group;
    }
    ui.horizontal(|ui| {
        ui.label(tr("Thời gian hiển thị", "Duration"));
        for secs in [3u8, 5, 8, 10] {
            ui.selectable_value(&mut p.seconds, secs, format!("{secs} s"));
        }
    });
    None
}

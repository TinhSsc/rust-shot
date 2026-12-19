use super::super::{anchor, collapsing, combo, scroll_target, slider};
use crate::ui::toolbar::*;

fn close_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        ui.label(tr("Khi đóng cửa sổ", "When closing"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            combo("on-close")
                .selected_text(match p.on_close {
                    crate::settings::preferences::CloseAction::Hide => {
                        tr("Ẩn xuống khay", "Hide to tray")
                    }
                    crate::settings::preferences::CloseAction::Quit => {
                        tr("Thoát ứng dụng", "Quit app")
                    }
                })
                .width(150.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut p.on_close,
                        crate::settings::preferences::CloseAction::Hide,
                        tr("Ẩn xuống khay", "Hide to tray"),
                    );
                    ui.selectable_value(
                        &mut p.on_close,
                        crate::settings::preferences::CloseAction::Quit,
                        tr("Thoát ứng dụng", "Quit app"),
                    );
                });
        });
    });
}

fn launch_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    collapsing("settings-general-launch", tr("Nâng cao", "Advanced"), None).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Khi mở ứng dụng", "On launch"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                combo("on-launch")
                    .selected_text(match p.on_launch {
                        crate::settings::preferences::LaunchAction::Nothing => {
                            tr("Không tự chụp/quay", "Do nothing")
                        }
                        crate::settings::preferences::LaunchAction::Photo => {
                            tr("Tự chụp ảnh", "Capture photo")
                        }
                        crate::settings::preferences::LaunchAction::Video => {
                            tr("Tự quay video", "Record video")
                        }
                    })
                    .width(160.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Nothing,
                            tr("Không tự chụp/quay", "Do nothing"),
                        );
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Photo,
                            tr("Tự chụp ảnh", "Capture photo"),
                        );
                        ui.selectable_value(
                            &mut p.on_launch,
                            crate::settings::preferences::LaunchAction::Video,
                            tr("Tự quay video", "Record video"),
                        );
                    });
            });
        });
    });
}

pub(super) fn reset_confirm(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let id = Id::new("reset-settings-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    if asking {
        ui.label(
            RichText::new(tr(
                "Khôi phục mặc định? Tệp, phiên đang chạy và mẫu cá nhân được giữ nguyên.",
                "Restore defaults? Files, running sessions and personal templates are kept.",
            ))
            .size(12.)
            .color(pp.muted),
        );
        ui.horizontal(|ui| {
            if ui.button(tr("Hủy", "Cancel")).clicked() {
                ui.data_mut(|d| d.insert_temp(id, false));
            }
            if ui.button(tr("Khôi phục", "Restore")).clicked() {
                let dirs = p.directories.clone();
                let templates = std::mem::take(&mut p.export.templates);
                *p = Preferences::default();
                p.directories = dirs;
                p.export.templates = templates;
                ui.data_mut(|d| d.insert_temp(id, false));
            }
        });
    } else if ui
        .button(tr("Khôi phục mặc định", "Restore defaults"))
        .clicked()
    {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
}

pub(super) fn group_0(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    anchor(ui, "general.top", |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Ngôn ngữ", "Language"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let vi_lang = Language::Vi.text().lang_vi;
                let en_lang = Language::En.text().lang_en;
                combo("lang")
                    .selected_text(if p.lang == Language::Vi {
                        vi_lang
                    } else {
                        en_lang
                    })
                    .width(140.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut p.lang, Language::Vi, vi_lang);
                        ui.selectable_value(&mut p.lang, Language::En, en_lang);
                    });
            });
        });
    });
    anchor(ui, "general.startup", |ui| {
        if crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            tr("Khởi động cùng Windows", "Start with Windows"),
            p.startup,
        ) {
            p.startup = !p.startup;
        }
    });
    anchor(ui, "general.close", |ui| close_row(ui, p, vi));
    launch_row(ui, p, vi);
    ui.separator();
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Ghi nhớ vị trí NAV", "Remember NAV position"),
        p.remember_position,
    ) {
        p.remember_position = !p.remember_position;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Ghi nhớ vùng chọn", "Remember selected area"),
        p.remember_area,
    ) {
        p.remember_area = !p.remember_area;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Ghi nhớ chế độ gần nhất", "Remember last mode"),
        p.remember_mode,
    ) {
        p.remember_mode = !p.remember_mode;
    }
    None
}

pub(super) fn group_1(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    anchor(ui, "photo.top", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add_sized([90., 28.], Label::new(tr("Định dạng", "Format")));
            for f in ["png", "jpg", "webp"] {
                ui.selectable_value(&mut p.format, f.into(), f.to_uppercase());
            }
        });
    });
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, tr("Tự lưu", "Auto save"), p.save_image)
    {
        p.save_image = !p.save_image;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Sao chép clipboard", "Copy to clipboard"),
        p.copy,
    ) {
        p.copy = !p.copy;
    }
    if !p.save_image && !p.copy {
        ui.label(
            RichText::new(tr(
                "Giữ ảnh để lưu hoặc sao chép thủ công.",
                "Keep the image to save or copy manually.",
            ))
            .size(12.)
            .color(pp.warning),
        );
    }
    slider(ui, tr("Hẹn giờ", "Delay"), &mut p.delay, 0..=10, " s");
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Chụp con trỏ", "Capture cursor"),
        p.cursor_photo,
    ) {
        p.cursor_photo = !p.cursor_photo;
    }
    let resp = collapsing(
        "settings-photo-advanced",
        tr("Nâng cao", "Advanced"),
        advanced_open,
    )
    .show(ui, |ui| {
        anchor(ui, "photo.release", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                tr("Chụp khi thả chuột", "Capture on release"),
                p.capture_on_release,
            ) {
                p.capture_on_release = !p.capture_on_release;
            }
        });
        anchor(ui, "photo.clipboard", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                tr("Bảo vệ clipboard", "Protect clipboard"),
                p.clipboard_protect,
            ) {
                p.clipboard_protect = !p.clipboard_protect;
            }
        });
        anchor(ui, "photo.snap", |ui| {
            if crate::ui::toolbar::panels::toggle_row(
                ui,
                pp,
                None,
                tr("Bắt cạnh cửa sổ", "Snap to windows"),
                p.effects.snap,
            ) {
                p.effects.snap = !p.effects.snap;
            }
        });
        if p.format != "png" {
            slider(
                ui,
                tr("Chất lượng", "Quality"),
                &mut p.quality,
                1..=100,
                "%",
            );
        }
    });
    scroll_target(ui, "photo.advanced", resp.header_response.rect);
    None
}

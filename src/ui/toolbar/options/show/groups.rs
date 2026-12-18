use super::super::slider;
use crate::ui::toolbar::*;

#[allow(unused_mut)]
pub(super) fn group_0(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        ui.label(tr("Ngôn ngữ", "Language"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ComboBox::from_id_salt("lang")
                .selected_text(if p.lang == Language::Vi {
                    "Tiếng Việt"
                } else {
                    "English"
                })
                .width(140.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut p.lang, Language::Vi, "Tiếng Việt");
                    ui.selectable_value(&mut p.lang, Language::En, "English");
                });
        });
    });
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Khởi động cùng Windows", "Start with Windows"),
        p.startup,
    ) {
        p.startup = !p.startup;
    }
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
    None
}

#[allow(unused_mut)]
pub(super) fn group_1(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal_wrapped(|ui| {
        ui.add_sized([90., 28.], Label::new(tr("Định dạng", "Format")));
        for f in ["png", "jpg", "webp"] {
            ui.selectable_value(&mut p.format, f.into(), f.to_uppercase());
        }
    });
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, tr("Tự lưu", "Auto save"), p.save_image)
    {
        p.save_image = !p.save_image;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tự sao chép", "Copy automatically"),
        p.copy,
    ) {
        p.copy = !p.copy;
    }
    if !p.save_image && !p.copy {
        ui.label(tr("Lưu từ thông báo", "Save from notification"));
    }
    slider(ui, tr("Hẹn giờ", "Delay"), &mut p.delay, 0..=10, " s");
    None
}

#[allow(unused_mut)]
pub(super) fn group_2(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;
    let count = p.export.applied_outputs().max(1);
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
    ui.horizontal_wrapped(|ui| {
        ui.add_sized([90., 28.], Label::new(tr("Tốc độ nguồn", "Source rate")));
        for f in [30, 60] {
            ui.selectable_value(&mut p.video.fps, f, format!("{f} FPS"));
        }
    });
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Hiện con trỏ", "Show pointer"),
        p.video.show_cursor,
    ) {
        p.video.show_cursor = !p.video.show_cursor;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Thu gọn tối đa khi quay", "Minimal while recording"),
        p.video.minimal,
    ) {
        p.video.minimal = !p.video.minimal;
    }
    slider(
        ui,
        tr("Đếm ngược", "Countdown"),
        &mut p.video.countdown_secs,
        0..=10,
        " s",
    );
    ui.label(tr(
        "Tốc độ nguồn dùng để kiểm tra FPS đích và lấy khung.",
        "The source rate feeds target-FPS checks and frame grabs.",
    ));
    cmd
}

#[allow(unused_mut)]
pub(super) fn group_3(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, tr("Micrô", "Microphone"), p.video.mic)
    {
        p.video.mic = !p.video.mic;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Âm thanh hệ thống", "System audio"),
        p.video.system_audio,
    ) {
        p.video.system_audio = !p.video.system_audio;
    }
    ui.label(tr(
        "Chưa thu âm thanh trong bản này.",
        "Audio is not recorded in this build yet.",
    ));
    None
}

#[allow(unused_mut)]
pub(super) fn group_6(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal_wrapped(|ui| {
        ui.add_sized([90., 28.], Label::new(tr("Chủ đề", "Theme")));
        for (i, name) in ["Windows", tr("Sáng", "Light"), tr("Tối", "Dark")]
            .into_iter()
            .enumerate()
        {
            ui.selectable_value(&mut p.theme, i as u8, name);
        }
    });
    ui.separator();
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Ghim mở rộng", "Keep expanded"),
        p.pinned,
    ) {
        p.pinned = !p.pinned;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tự thu gọn khi quay", "Collapse on record"),
        p.auto_fold,
    ) {
        p.auto_fold = !p.auto_fold;
    }
    None
}

#[allow(unused_mut)]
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
        tr("Báo thành công", "Success notifications"),
        p.notices,
    ) {
        p.notices = !p.notices;
    }
    if crate::ui::toolbar::panels::toggle_row(ui, pp, None, tr("Xem trước", "Preview"), p.preview)
    {
        p.preview = !p.preview;
    }
    slider(
        ui,
        tr("Thời gian hiển thị", "Duration"),
        &mut p.seconds,
        2..=15,
        " s",
    );
    None
}

#[allow(unused_mut)]
pub(super) fn group_8(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    slider(
        ui,
        tr("Tốc độ bit", "Bitrate"),
        &mut p.video.bitrate_kbps,
        1000..=50000,
        " kbps",
    );
    ui.label(
        RichText::new(tr(
            "Giá trị cao cho hình rõ hơn nhưng tệp sẽ lớn hơn.",
            "Higher rates increase detail and file size.",
        ))
        .color(pp.muted),
    );
    ui.separator();
    if ui
        .button(tr("Khôi phục mặc định", "Restore defaults"))
        .clicked()
    {
        *p = Preferences::default();
    }
    None
}

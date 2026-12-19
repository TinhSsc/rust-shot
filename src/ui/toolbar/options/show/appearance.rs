use crate::ui::toolbar::*;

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
    ui.horizontal(|ui| {
        ui.label(tr("Kích thước NAV", "NAV size"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ComboBox::from_id_salt("nav-level")
                .selected_text(match p.nav_level {
                    crate::settings::preferences::NavLevel::Full => tr("Đầy đủ", "Full"),
                    crate::settings::preferences::NavLevel::Narrow => tr("Hẹp", "Narrow"),
                    crate::settings::preferences::NavLevel::Folded => tr("Thu gọn", "Collapsed"),
                })
                .width(130.)
                .show_ui(ui, |ui| {
                    use crate::settings::preferences::NavLevel::*;
                    for (v, label) in [
                        (Full, tr("Đầy đủ", "Full")),
                        (Narrow, tr("Hẹp", "Narrow")),
                        (Folded, tr("Thu gọn", "Collapsed")),
                    ] {
                        ui.selectable_value(&mut p.nav_level, v, label);
                    }
                });
        });
    });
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
    ui.horizontal(|ui| {
        ui.label(tr("Chuyển động", "Motion"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ComboBox::from_id_salt("motion-level")
                .selected_text(p.motion.label(vi))
                .width(140.)
                .show_ui(ui, |ui| {
                    for level in crate::settings::preferences::MotionLevel::all() {
                        ui.selectable_value(&mut p.motion, level, level.label(vi));
                    }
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

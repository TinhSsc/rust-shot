use super::super::slider;
use crate::ui::toolbar::*;

pub(super) fn group_10(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        ui.label(tr("Chuyển động", "Motion"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ComboBox::from_id_salt("effects-motion")
                .selected_text(p.motion.label(vi))
                .width(140.)
                .show_ui(ui, |ui| {
                    for level in crate::settings::preferences::MotionLevel::all() {
                        ui.selectable_value(&mut p.motion, level, level.label(vi));
                    }
                });
        });
    });
    ui.separator();
    effects_selection(ui, p, pp, vi);
    effects_recording(ui, p, pp, vi);
    effects_motion(ui, p, pp, vi);
    effects_sounds(ui, p, pp, vi);
    let reset_id = Id::new("reset-effects-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(reset_id).unwrap_or(false));
    if asking {
        ui.label(tr(
            "Đặt lại hiệu ứng và âm báo về mặc định?",
            "Reset effects and sounds to defaults?",
        ));
        ui.horizontal(|ui| {
            if ui.button(tr("Hủy", "Cancel")).clicked() {
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
            if ui.button(tr("Đặt lại", "Reset")).clicked() {
                p.effects = Default::default();
                p.flash = true;
                p.motion = crate::settings::preferences::MotionLevel::System;
                p.reduce_motion = false;
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
        });
    } else if ui.button(tr("Đặt lại hiệu ứng", "Reset effects")).clicked() {
        ui.data_mut(|d| d.insert_temp(reset_id, true));
    }
    None
}

fn effects_selection(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong(tr("Vùng chọn và ảnh", "Selection and photo"));
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Mờ nền khi chọn vùng", "Selection fade"),
        p.effects.mask,
    ) {
        p.effects.mask = !p.effects.mask;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Nét đứt khi kéo", "Moving selection dashes"),
        p.effects.dashes,
    ) {
        p.effects.dashes = !p.effects.dashes;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Bắt cạnh cửa sổ", "Snap to windows"),
        p.effects.snap,
    ) {
        p.effects.snap = !p.effects.snap;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Lóe vùng sau khi chụp", "Capture flash"),
        p.effects.region_flash,
    ) {
        p.effects.region_flash = !p.effects.region_flash;
    }
    slider(
        ui,
        tr("Độ sáng", "Brightness"),
        &mut p.effects.brightness,
        0..=100,
        "%",
    );
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Nhấn viền khi chụp", "Capture border pulse"),
        p.flash,
    ) {
        p.flash = !p.flash;
    }
}

fn effects_recording(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong(tr("Quay video", "Recording"));
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Viền vùng quay", "Recording border"),
        p.effects.border,
    ) {
        p.effects.border = !p.effects.border;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Chuyển động viền quay", "Moving recording border"),
        p.effects.march,
    ) {
        p.effects.march = !p.effects.march;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Nhịp chấm REC", "REC pulse"),
        p.effects.pulse,
    ) {
        p.effects.pulse = !p.effects.pulse;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Hiệu ứng đếm ngược", "Countdown animation"),
        p.effects.count,
    ) {
        p.effects.count = !p.effects.count;
    }
}

fn effects_motion(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong(tr("Chuyển động", "Motion"));
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Chuyển động thanh công cụ", "Toolbar motion"),
        p.effects.nav,
    ) {
        p.effects.nav = !p.effects.nav;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Chuyển động biểu tượng", "Icon motion"),
        p.effects.icons,
    ) {
        p.effects.icons = !p.effects.icons;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Nút và công tắc", "Buttons and switches"),
        p.effects.buttons,
    ) {
        p.effects.buttons = !p.effects.buttons;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Chuyển động menu", "Menu motion"),
        p.effects.menus,
    ) {
        p.effects.menus = !p.effects.menus;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Hiệu ứng chú thích", "Tooltip effects"),
        p.effects.tips,
    ) {
        p.effects.tips = !p.effects.tips;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Hiệu ứng thông báo", "Notification effects"),
        p.effects.toast,
    ) {
        p.effects.toast = !p.effects.toast;
    }
}

#[allow(clippy::too_many_arguments)]
fn effects_sounds(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.strong(tr("Âm báo", "Sounds"));
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Bật âm báo ứng dụng", "Enable app sounds"),
        p.effects.sound,
    ) {
        p.effects.sound = !p.effects.sound;
    }
    slider(
        ui,
        tr("Âm lượng", "Volume"),
        &mut p.effects.volume,
        0..=100,
        "%",
    );
    ui.add_enabled_ui(p.effects.sound, |ui| {
        effects_sound_cues(ui, p, pp, vi);
    });
}

fn effects_sound_cues(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tiếng màn trập", "Shutter"),
        p.effects.shutter,
    ) {
        p.effects.shutter = !p.effects.shutter;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Nhịp đếm ngược", "Countdown ticks"),
        p.effects.tick,
    ) {
        p.effects.tick = !p.effects.tick;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Bắt đầu/dừng quay", "Start/stop recording"),
        p.effects.record,
    ) {
        p.effects.record = !p.effects.record;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tạm dừng/tiếp tục", "Pause/resume"),
        p.effects.pause,
    ) {
        p.effects.pause = !p.effects.pause;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Lưu thành công", "Success"),
        p.effects.success,
    ) {
        p.effects.success = !p.effects.success;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Cảnh báo lỗi", "Error"),
        p.effects.error,
    ) {
        p.effects.error = !p.effects.error;
    }
    if p.effects.volume == 0
        || (!p.effects.shutter
            && !p.effects.record
            && !p.effects.error
            && !p.effects.pause
            && !p.effects.success
            && !p.effects.tick)
    {
        ui.label(
            RichText::new(tr(
                "Đang im lặng: âm lượng 0 hoặc mọi âm báo đều tắt.",
                "Silent: volume is 0 or every cue is off.",
            ))
            .size(11.)
            .color(pp.muted),
        );
    }
}

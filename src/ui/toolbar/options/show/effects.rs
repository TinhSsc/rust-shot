use super::super::slider;
use crate::ui::toolbar::*;

pub(super) fn group_10(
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
        tr("Giảm chuyển động", "Reduce motion"),
        p.reduce_motion,
    ) {
        p.reduce_motion = !p.reduce_motion;
    }
    ui.separator();
    effects_selection(ui, p, pp, vi);
    effects_recording(ui, p, pp, vi);
    effects_motion(ui, p, pp, vi);
    effects_sounds(ui, p, pp, vi);
    if ui.button(tr("Đặt lại hiệu ứng", "Reset effects")).clicked() {
        p.effects = Default::default();
        p.flash = true;
        p.reduce_motion = false;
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
        tr("Bắt đầu và dừng quay", "Start and stop"),
        p.effects.record,
    ) {
        p.effects.record = !p.effects.record;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        tr("Tạm dừng và tiếp tục", "Pause and resume"),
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
}

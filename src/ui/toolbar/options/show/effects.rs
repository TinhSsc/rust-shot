use super::super::slider;
use crate::ui::toolbar::*;

pub(super) fn group_10(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    effects_selection(ui, p, pp, vi);
    effects_recording(ui, p, pp, vi);
    effects_motion(ui, p, pp, vi);
    effects_sounds(ui, p, pp, vi);
    let reset_id = Id::new("reset-effects-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(reset_id).unwrap_or(false));
    if asking {
        ui.label(crate::i18n::text(vi).reset_effects_and_sounds_to_defaults);
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::text(vi).cancel_2).clicked() {
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
            if ui.button(crate::i18n::text(vi).reset_2).clicked() {
                p.effects = Default::default();
                p.flash = true;
                p.motion = crate::settings::preferences::MotionLevel::System;
                p.reduce_motion = false;
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
        });
    } else if ui.button(crate::i18n::text(vi).reset_effects).clicked() {
        ui.data_mut(|d| d.insert_temp(reset_id, true));
    }
    None
}

fn effects_selection(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    ui.strong(crate::i18n::text(vi).selection_and_photo);
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).selection_fade,
        p.effects.mask,
    ) {
        p.effects.mask = !p.effects.mask;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).moving_selection_dashes,
        p.effects.dashes,
    ) {
        p.effects.dashes = !p.effects.dashes;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).snap_to_windows,
        p.effects.snap,
    ) {
        p.effects.snap = !p.effects.snap;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).capture_flash,
        p.effects.region_flash,
    ) {
        p.effects.region_flash = !p.effects.region_flash;
    }
    slider(
        ui,
        crate::i18n::text(vi).brightness,
        &mut p.effects.brightness,
        0..=100,
        "%",
    );
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).capture_border_pulse,
        p.flash,
    ) {
        p.flash = !p.flash;
    }
}

fn effects_recording(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    ui.strong(crate::i18n::text(vi).recording);
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).recording_border,
        p.effects.border,
    ) {
        p.effects.border = !p.effects.border;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).moving_recording_border,
        p.effects.march,
    ) {
        p.effects.march = !p.effects.march;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).rec_pulse,
        p.effects.pulse,
    ) {
        p.effects.pulse = !p.effects.pulse;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).countdown_animation,
        p.effects.count,
    ) {
        p.effects.count = !p.effects.count;
    }
}

fn effects_motion(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    ui.strong(crate::i18n::text(vi).motion);
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).toolbar_motion,
        p.effects.nav,
    ) {
        p.effects.nav = !p.effects.nav;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).icon_motion,
        p.effects.icons,
    ) {
        p.effects.icons = !p.effects.icons;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).buttons_and_switches,
        p.effects.buttons,
    ) {
        p.effects.buttons = !p.effects.buttons;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).menu_motion,
        p.effects.menus,
    ) {
        p.effects.menus = !p.effects.menus;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).tooltip_effects,
        p.effects.tips,
    ) {
        p.effects.tips = !p.effects.tips;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).notification_effects,
        p.effects.toast,
    ) {
        p.effects.toast = !p.effects.toast;
    }
}

#[allow(clippy::too_many_arguments)]
fn effects_sounds(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    ui.strong(crate::i18n::text(vi).sounds);
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).enable_app_sounds,
        p.effects.sound,
    ) {
        p.effects.sound = !p.effects.sound;
    }
    slider(
        ui,
        crate::i18n::text(vi).volume,
        &mut p.effects.volume,
        0..=100,
        "%",
    );
    ui.add_enabled_ui(p.effects.sound, |ui| {
        effects_sound_cues(ui, p, pp, vi);
    });
}

fn effects_sound_cues(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).shutter,
        p.effects.shutter,
    ) {
        p.effects.shutter = !p.effects.shutter;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).countdown_ticks,
        p.effects.tick,
    ) {
        p.effects.tick = !p.effects.tick;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).start_stop_recording,
        p.effects.record,
    ) {
        p.effects.record = !p.effects.record;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).pause_resume,
        p.effects.pause,
    ) {
        p.effects.pause = !p.effects.pause;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).success,
        p.effects.success,
    ) {
        p.effects.success = !p.effects.success;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).error,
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
            RichText::new(crate::i18n::text(vi).silent_volume_is_0_or_every_cue_is_off)
                .size(11.)
                .color(pp.muted),
        );
    }
}

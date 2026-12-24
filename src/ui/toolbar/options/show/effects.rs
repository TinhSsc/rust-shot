use super::super::slider;
use crate::ui::toolbar::panels::toggle_row;
use crate::ui::toolbar::*;

pub(super) fn effects_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    effects_selection(ui, p, pp, vi);
    effects_recording(ui, p, pp, vi);
    effects_motion(ui, p, pp, vi);
    let reset_id = Id::new("reset-effects-confirm");
    let asking = ui.data(|d| d.get_temp::<bool>(reset_id).unwrap_or(false));
    if asking {
        ui.label(crate::i18n::text(vi).reset_section_confirm);
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::text(vi).cancel_2).clicked() {
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
            if ui.button(crate::i18n::text(vi).reset_2).clicked() {
                reset_visual_effects(p);
                ui.data_mut(|d| d.insert_temp(reset_id, false));
            }
        });
    } else if ui.button(crate::i18n::text(vi).reset_effects).clicked() {
        ui.data_mut(|d| d.insert_temp(reset_id, true));
    }
}

fn reset_visual_effects(p: &mut Preferences) {
    let default = crate::settings::preferences::Effects::default();
    p.effects.mask = default.mask;
    p.effects.dashes = default.dashes;
    p.effects.snap = default.snap;
    p.effects.region_flash = default.region_flash;
    p.effects.brightness = default.brightness;
    p.effects.border = default.border;
    p.effects.march = default.march;
    p.effects.pulse = default.pulse;
    p.effects.count = default.count;
    p.effects.nav = default.nav;
    p.effects.icons = default.icons;
    p.effects.buttons = default.buttons;
    p.effects.menus = default.menus;
    p.effects.tips = default.tips;
    p.effects.toast = default.toast;
    p.flash = true;
    p.motion = crate::settings::preferences::MotionLevel::System;
    p.reduce_motion = false;
}

pub(super) fn sounds_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    toggle(
        ui,
        pp,
        crate::i18n::text(vi).enable_app_sounds,
        &mut p.effects.sound,
    );
    ui.add_enabled_ui(p.effects.sound, |ui| {
        slider(
            ui,
            crate::i18n::text(vi).volume,
            &mut p.effects.volume,
            0..=100,
            "%",
        );
        effects_sound_cues(ui, p, pp, vi);
    });
}

fn effects_selection(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    ui.strong(t.selection_and_photo);
    toggle(ui, pp, t.selection_fade, &mut p.effects.mask);
    toggle(ui, pp, t.moving_selection_dashes, &mut p.effects.dashes);
    toggle(ui, pp, t.snap_to_windows, &mut p.effects.snap);
    toggle(ui, pp, t.capture_flash, &mut p.effects.region_flash);
    slider(ui, t.brightness, &mut p.effects.brightness, 0..=100, "%");
    toggle(ui, pp, t.capture_border_pulse, &mut p.flash);
}

fn effects_recording(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    ui.strong(t.recording);
    toggle(ui, pp, t.recording_border, &mut p.effects.border);
    toggle(ui, pp, t.moving_recording_border, &mut p.effects.march);
    toggle(ui, pp, t.rec_pulse, &mut p.effects.pulse);
    toggle(ui, pp, t.countdown_animation, &mut p.effects.count);
}

fn effects_motion(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    ui.strong(t.motion);
    toggle(ui, pp, t.toolbar_motion, &mut p.effects.nav);
    toggle(ui, pp, t.icon_motion, &mut p.effects.icons);
    toggle(ui, pp, t.buttons_and_switches, &mut p.effects.buttons);
    toggle(ui, pp, t.menu_motion, &mut p.effects.menus);
    toggle(ui, pp, t.tooltip_effects, &mut p.effects.tips);
    toggle(ui, pp, t.notification_effects, &mut p.effects.toast);
}

fn effects_sound_cues(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    toggle(ui, pp, t.shutter, &mut p.effects.shutter);
    toggle(ui, pp, t.countdown_ticks, &mut p.effects.tick);
    toggle(ui, pp, t.start_stop_recording, &mut p.effects.record);
    toggle(ui, pp, t.pause_resume, &mut p.effects.pause);
    toggle(ui, pp, t.success, &mut p.effects.success);
    toggle(ui, pp, t.error, &mut p.effects.error);
    if p.effects.volume == 0
        || (!p.effects.shutter
            && !p.effects.record
            && !p.effects.error
            && !p.effects.pause
            && !p.effects.success
            && !p.effects.tick)
    {
        ui.label(
            RichText::new(t.silent_volume_is_0_or_every_cue_is_off)
                .size(11.)
                .color(pp.muted),
        );
    }
}

fn toggle(ui: &mut Ui, pp: &theme::Palette, label: &str, value: &mut bool) {
    if toggle_row(ui, pp, None, label, *value) {
        *value = !*value;
    }
}

use super::super::anchor;
use crate::ui::toolbar::panels::combo_row;
use crate::ui::toolbar::panels::toggle_row;
use crate::ui::toolbar::*;

pub(super) fn appearance_body(ui: &mut Ui, p: &mut Preferences, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    anchor(ui, "general.theme", |ui| {
        let items = (0..theme::THEME_COUNT)
            .map(|id| (id, theme::theme_label(id, vi).to_owned()))
            .collect();
        combo_row(ui, "theme-choice", t.theme, &mut p.theme, 150., items);
    });
    anchor(ui, "general.font", |ui| {
        let items = (0..theme::FONT_COUNT)
            .map(|id| (id, theme::font_label(id).to_owned()))
            .collect();
        combo_row(ui, "font-choice", t.font, &mut p.font, 150., items);
    });
    anchor(ui, "general.motion", |ui| {
        let items = crate::settings::preferences::MotionLevel::all()
            .into_iter()
            .map(|m| (m, m.label(vi).to_owned()))
            .collect();
        combo_row(ui, "motion-level", t.motion, &mut p.motion, 150., items);
    });
    if p.motion == crate::settings::preferences::MotionLevel::System
        && !crate::platform::accessibility::animations_enabled()
    {
        ui.label(
            RichText::new(
                t.windows_animations_are_off_motion_is_reduced_temporarily_and_your_choice_is_kept,
            )
            .size(11.)
            .color(pp.muted),
        );
    }
    toggle(ui, pp, t.auto_collapse, &mut p.auto_fold);
    toggle(ui, pp, t.keep_expanded, &mut p.pinned);
}

pub(super) fn notifications_display_body(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) {
    let t = crate::i18n::text(vi);
    anchor(ui, "notifications.success", |ui| {
        toggle(ui, pp, t.success_notifications, &mut p.notices);
    });
    ui.add_enabled_ui(p.notices, |ui| {
        toggle(ui, pp, t.image_preview, &mut p.preview);
        toggle(ui, pp, t.time_bar, &mut p.notice_bar);
        toggle(ui, pp, t.group_consecutive, &mut p.notice_group);
        ui.horizontal(|ui| {
            ui.label(t.duration);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for secs in [10u8, 8, 5, 3] {
                    ui.selectable_value(&mut p.seconds, secs, format!("{secs} s"));
                }
            });
        });
    });
}

fn toggle(ui: &mut Ui, pp: &theme::Palette, label: &str, value: &mut bool) {
    if toggle_row(ui, pp, None, label, *value) {
        *value = !*value;
    }
}

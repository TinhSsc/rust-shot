use super::super::{anchor, combo};
use crate::ui::toolbar::*;

pub(super) fn group_6(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    anchor(ui, "general.theme", |ui| {
        ui.horizontal(|ui| {
            ui.label(crate::i18n::text(vi).theme);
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
            ui.label(crate::i18n::text(vi).font);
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
            ui.label(crate::i18n::text(vi).motion);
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
            RichText::new(crate::i18n::text(vi).windows_animations_are_off_motion_is_reduced_temporarily_and_your_choice_is_kept)
            .size(11.)
            .color(pp.muted),
        );
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).auto_collapse,
        p.auto_fold,
    ) {
        p.auto_fold = !p.auto_fold;
    }
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).keep_expanded,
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
    if crate::ui::toolbar::panels::toggle_row(
        ui,
        pp,
        None,
        crate::i18n::text(vi).success_notifications,
        p.notices,
    ) {
        p.notices = !p.notices;
    }
    if p.notices
        && crate::ui::toolbar::panels::toggle_row(
            ui,
            pp,
            None,
            crate::i18n::text(vi).image_preview,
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
            crate::i18n::text(vi).time_bar,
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
            crate::i18n::text(vi).group_consecutive,
            p.notice_group,
        )
    {
        p.notice_group = !p.notice_group;
    }
    ui.horizontal(|ui| {
        ui.label(crate::i18n::text(vi).duration);
        for secs in [3u8, 5, 8, 10] {
            ui.selectable_value(&mut p.seconds, secs, format!("{secs} s"));
        }
    });
    None
}

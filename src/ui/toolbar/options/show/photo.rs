use super::super::{anchor, combo, slider};
use super::defaults;
use crate::ui::toolbar::panels::{
    card_frame, collapsible_card, combo_row, section_card, toggle_row,
};
use crate::ui::toolbar::*;

pub(super) fn photo_page(
    ui: &mut Ui,
    p: &mut Preferences,
    pp: &theme::Palette,
    vi: bool,
    advanced_open: Option<bool>,
) {
    let t = crate::i18n::text(vi);
    let out = section_card(
        ui,
        vi,
        Icon::Camera,
        t.sec_photo_format,
        Some("photo.format"),
        defaults::photo_format_modified(p),
        true,
        |ui| {
            let items = ["png", "jpg", "webp"]
                .into_iter()
                .map(|f| (f.to_owned(), f.to_uppercase()))
                .collect();
            combo_row(ui, "photo-format", t.format, &mut p.format, 150., items);
            anchor(ui, "photo.quality", |ui| {
                if p.format != "png" {
                    photo_quality_row(ui, p, vi);
                }
            });
        },
    );
    if out {
        defaults::reset_photo_format(p);
    }
    anchor(ui, "photo.autosave", |ui| {
        card_frame(ui, |ui| toggle(ui, pp, t.auto_save, &mut p.save_image));
    });
    section_card(
        ui,
        vi,
        Icon::Grid,
        t.sec_copy_image,
        Some("photo.copy"),
        false,
        false,
        |ui| {
            toggle(ui, pp, t.copy_to_clipboard, &mut p.copy);
            anchor(ui, "photo.clipboard", |ui| {
                toggle(ui, pp, t.protect_clipboard, &mut p.clipboard_protect)
            });
            if !p.save_image && !p.copy {
                ui.label(
                    RichText::new(t.keep_the_image_to_save_or_copy_manually)
                        .size(12.)
                        .color(pp.warning),
                );
            }
        },
    );
    card_frame(ui, |ui| slider(ui, t.delay, &mut p.delay, 0..=10, " s"));
    card_frame(ui, |ui| {
        toggle(ui, pp, t.capture_cursor, &mut p.cursor_photo)
    });
    collapsible_card(
        ui,
        "settings-photo-advanced",
        t.advanced,
        "photo.advanced",
        advanced_open,
        |ui| {
            anchor(ui, "photo.release", |ui| {
                toggle(ui, pp, t.capture_on_release, &mut p.capture_on_release)
            });
            anchor(ui, "photo.snap", |ui| {
                toggle(ui, pp, t.snap_to_windows, &mut p.effects.snap)
            });
        },
    );
}

fn toggle(ui: &mut Ui, pp: &theme::Palette, label: &str, value: &mut bool) {
    if toggle_row(ui, pp, None, label, *value) {
        *value = !*value;
    }
}

fn photo_quality_row(ui: &mut Ui, p: &mut Preferences, vi: bool) {
    let t = crate::i18n::text(vi);
    const PRESETS: [u8; 4] = [80, 90, 95, 100];
    let custom = !PRESETS.contains(&p.quality);
    let selected = if custom {
        t.custom_quality.to_owned()
    } else {
        format!("{}%", p.quality)
    };
    ui.horizontal(|ui| {
        ui.label(t.quality);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            combo("photo-quality")
                .selected_text(selected)
                .width(120.)
                .show_ui(ui, |ui| {
                    for q in PRESETS {
                        ui.selectable_value(&mut p.quality, q, format!("{q}%"));
                    }
                    if ui.selectable_label(custom, t.custom_quality).clicked() && !custom {
                        p.quality = 90;
                    }
                });
        });
    });
    if custom {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(theme::slider(
                Slider::new(&mut p.quality, 1..=100).suffix("%"),
            ));
        });
    }
}

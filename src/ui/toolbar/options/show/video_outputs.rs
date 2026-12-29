use crate::core::export::{AudioMode, ExportSet, Quality};
use crate::ui::toolbar::panels::toggle_row;
use crate::ui::toolbar::*;
mod shared;
pub(crate) use shared::file_count;
pub(super) use shared::shared;

type PresetRow = (
    &'static str,
    fn(&crate::i18n::Text) -> &'static str,
    &'static str,
    u32,
    u32,
    u32,
);

const MENU_ITEMS: [PresetRow; 6] = [
    ("yt16", |t| t.preset_youtube_16_9, "16:9", 1920, 1080, 30),
    ("tt9", |t| t.preset_tiktok_9_16, "9:16", 1080, 1920, 30),
    ("ig45", |t| t.preset_instagram_4_5, "4:5", 1080, 1350, 30),
    ("sq11", |t| t.preset_square_1_1, "1:1", 1080, 1080, 30),
    ("webm", |t| t.preset_webm_light, "16:9", 1920, 1080, 30),
    ("mkv", |t| t.preset_mkv_archive, "16:9", 1920, 1080, 30),
];

pub(super) fn remove_output_draft(
    draft: &mut ExportSet,
    editing: &mut usize,
    index: usize,
) -> bool {
    if draft.outputs.len() <= 1 || index >= draft.outputs.len() {
        return false;
    }
    draft.outputs.remove(index);
    draft.template.clear();
    if index < *editing {
        *editing -= 1;
    }
    *editing = (*editing).min(draft.outputs.len().saturating_sub(1));
    true
}

pub(super) fn outputs_card(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let count = a.prefs.export.draft.outputs.len();
    let mut cmd = None;
    let mut remove_at = None;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(17., 20.), Sense::hover());
        Icon::Grid.paint_motion(
            ui,
            ui.id().with("outputs-grid"),
            r.center(),
            pp.blue,
            16.,
            false,
            false,
            0.,
            true,
        );
        ui.label(RichText::new(t.outputs_title).size(15.).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            add_button(ui, a, pp, vi, &mut cmd)
        });
    });
    for index in 0..count {
        if index > 0 {
            ui.separator();
        }
        let id = a.prefs.export.draft.outputs[index].id.clone();
        ui.push_id(id, |ui| {
            output_item(ui, a, pp, vi, index, &mut remove_at, &mut cmd)
        });
        if remove_at.is_some() {
            break;
        }
    }
    let undo = ui.id().with("removed-output");
    if let Some(index) = remove_at {
        let snapshot = a.prefs.export.draft.clone();
        remove_output_draft(&mut a.prefs.export.draft, &mut a.export.editing, index);
        ui.data_mut(|d| d.insert_temp(undo, (snapshot, a.prefs.export.draft.clone())));
    }
    if let Some((before, after)) = ui.data(|d| d.get_temp::<(ExportSet, ExportSet)>(undo)) {
        if after == a.prefs.export.draft && ui.small_button(t.undo).clicked() {
            a.prefs.export.draft = before;
            ui.data_mut(|d| d.remove::<(ExportSet, ExportSet)>(undo));
        }
    }
    ui.separator();
    cmd
}

#[allow(clippy::too_many_arguments)]
fn output_item(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    index: usize,
    remove_at: &mut Option<usize>,
    cmd: &mut Option<Command>,
) {
    let t = crate::i18n::text(vi);
    let (mut enabled, name, quality) = {
        let out = &a.prefs.export.draft.outputs[index];
        (out.enabled, out.name.clone(), out.quality)
    };
    let multiple = a.prefs.export.draft.outputs.len() > 1;
    let allowed = !enabled || a.prefs.export.draft.enabled_count() > 1;
    let summary = output_line(a, index, vi);
    let mut edit = false;
    let mut trash = false;
    let key = ui.id().with("open-output");
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    let out = &a.prefs.export.draft.outputs[index];
    let format = out.encode.container.label();
    let summary = summary
        .split_once(" · ")
        .map_or(summary.as_str(), |(_, s)| s);
    ui.horizontal(|ui| {
        let reserve = if multiple { 95. } else { 46. };
        let width = (ui.available_width() - reserve).max(80.);
        let (r, hit) = ui.allocate_exact_size(vec2(width, 46.), Sense::click());
        if hit.clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(key, open));
        }
        let color = if hit.hovered() || open {
            pp.blue
        } else if enabled {
            pp.text
        } else {
            pp.muted
        };
        let painter = ui.painter_at(r);
        let chevron = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        chevron.paint(ui, pos2(r.left() + 11., r.center().y), color, 14.);
        let badge = Rect::from_center_size(pos2(r.left() + 46., r.center().y), vec2(52., 23.));
        painter.rect_filled(badge, 6, pp.tab_active);
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            format,
            theme::strong(11.),
            pp.blue,
        );
        painter.text(
            pos2(r.left() + 81., r.center().y - 9.),
            Align2::LEFT_CENTER,
            &name,
            theme::strong(14.),
            color,
        );
        painter.text(
            pos2(r.left() + 81., r.center().y + 10.),
            Align2::LEFT_CENTER,
            summary,
            FontId::proportional(12.),
            pp.muted,
        );
        hit.on_hover_text(format!("{name} · {summary}"));
        if multiple {
            ui.allocate_ui(vec2(42., 32.), |ui| {
                ui.add_enabled_ui(allowed, |ui| {
                    if toggle_row(ui, pp, None, "", enabled) {
                        enabled = !enabled;
                    }
                });
            });
        }
        icon_menu_button(ui, Icon::More, t.more, 15., |ui| {
            if a.prefs.export.draft.outputs.len() < a.prefs.export.draft.limit()
                && ui.button(t.flow_duplicate).clicked()
            {
                let outputs = &mut a.prefs.export.draft.outputs;
                let mut copy = outputs[index].clone();
                (copy.id, copy.file.suffix) = crate::core::export::free_output_id(outputs);
                copy.name = format!("{} ({})", copy.name, copy.id);
                outputs.push(copy);
                ui.close_menu();
            }
            if ui.button(t.advanced).clicked() {
                edit = true;
                ui.close_menu();
            }
            if multiple && allowed && ui.button(t.delete).clicked() {
                trash = true;
                ui.close_menu();
            }
        });
    });
    if open {
        Frame::new()
            .fill(pp.tab_active.gamma_multiply(0.45))
            .corner_radius(9.)
            .inner_margin(9.)
            .show(ui, |ui| {
                if shared::overrides(ui, a, index, vi) {
                    quality_row(ui, vi, quality, a, index);
                }
            });
    }
    if enabled != a.prefs.export.draft.outputs[index].enabled {
        a.prefs.export.draft.outputs[index].enabled = enabled;
        a.prefs.export.draft.template.clear();
    }
    if edit {
        *cmd = Some(Command::OpenExportOutput(index));
    }
    if trash {
        *remove_at = Some(index);
    }
}

fn quality_row(ui: &mut Ui, vi: bool, quality: Quality, a: &mut State, index: usize) {
    let mut picked = quality;
    let mut items: Vec<_> = Quality::all_quick()
        .into_iter()
        .map(|q| (q, q.label(vi).to_owned()))
        .collect();
    if quality == Quality::Custom {
        items.push((quality, quality.label(vi).to_owned()));
    }
    crate::ui::toolbar::panels::combo_row(
        ui,
        "output-quality",
        crate::i18n::text(vi).quality,
        &mut picked,
        150.,
        items,
    );
    if picked != quality {
        let source = a
            .bar_source()
            .map(|r| (r.w.max(1) as u32, r.h.max(1) as u32));
        let fps = a.source_fps();
        a.prefs.export.draft.template.clear();
        a.prefs
            .export
            .draft
            .set_quality(Some(index), picked, source, fps);
    }
}

pub(super) fn output_line(a: &State, index: usize, vi: bool) -> String {
    let t = crate::i18n::text(vi);
    let out = &a.prefs.export.draft.outputs[index];
    let cfg = &a.prefs.export;
    let mut parts = vec![out.encode.container.label().to_owned()];
    let height = if out.follow_source { 0 } else { out.height };
    if height != shared::height(cfg) || cfg.extra.contains_key(&format!("size:{}", out.id)) {
        parts.push(if out.follow_source {
            t.source_frame.into()
        } else {
            format!("{}×{}", out.width, out.height)
        });
    }
    if !out.fps_source {
        parts.push(format!("{} FPS", out.fps));
    }
    if out.encode.container != crate::core::export::Container::Gif {
        if out.quality != shared::quality(cfg)
            || cfg.extra.contains_key(&format!("quality:{}", out.id))
        {
            parts.push(out.quality.label(vi).to_owned());
        }
        if out.audio.mode == AudioMode::Off {
            parts.push(t.no_audio_short.into());
        }
    }
    if !out.enabled {
        parts.insert(1, t.disabled.into());
    }
    if parts.len() == 1 {
        parts.push(t.common_output.into());
    }
    parts.join(" · ")
}

fn add_button(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    cmd: &mut Option<Command>,
) {
    let t = crate::i18n::text(vi);
    let full = a.prefs.export.draft.outputs.len() >= a.prefs.export.draft.limit();
    let button = Button::new(RichText::new(t.flow_add).color(pp.blue).strong()).frame(false);
    if full {
        ui.add_enabled(false, button);
        return;
    }
    let mut picked: Option<&'static str> = None;
    let mut custom = false;
    eframe::egui::menu::menu_custom_button(ui, button, |ui| {
        ui.spacing_mut().item_spacing.y = 2.;
        ui.horizontal_wrapped(|ui| {
            for c in crate::core::export::Container::all() {
                if ui.button(c.label()).clicked() {
                    shared::append(a, c);
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        ui.label(RichText::new(t.presets_group).size(11.).color(pp.muted));
        for (key, label, ratio, w, h, fps) in MENU_ITEMS {
            let subtitle = format!("{ratio} · {w}×{h} · {fps} FPS");
            preset_menu_row(ui, pp, (label)(t), &subtitle, &mut picked, key);
        }
        ui.separator();
        custom_menu_row(ui, pp, t.custom_ellipsis, &mut custom);
        if ui.button(t.change_2).clicked() {
            *cmd = Some(Command::OpenExport(ExportView::Library));
            ui.close_menu();
        }
    });
    if let Some(key) = picked {
        *cmd = Some(Command::AddExportPresetOutput(key));
    }
    if custom {
        *cmd = Some(Command::AddExportCustomOutput);
    }
}

fn preset_menu_row(
    ui: &mut Ui,
    pp: &theme::Palette,
    title: &str,
    subtitle: &str,
    picked: &mut Option<&'static str>,
    key: &'static str,
) {
    let (r, resp) = ui.allocate_exact_size(vec2(240., 38.), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6, pp.tab_active);
    }
    ui.painter().text(
        pos2(r.left() + 8., r.top() + 12.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(13.),
        pp.text,
    );
    ui.painter().text(
        pos2(r.left() + 8., r.top() + 28.),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.),
        pp.muted,
    );
    if resp.clicked() {
        *picked = Some(key);
        ui.close_menu();
    }
}

fn custom_menu_row(ui: &mut Ui, pp: &theme::Palette, label: &str, custom: &mut bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(240., 30.), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6, pp.tab_active);
    }
    Icon::Plus.paint(ui, pos2(r.left() + 14., r.center().y), pp.blue, 14.);
    ui.painter().text(
        pos2(r.left() + 28., r.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::strong(13.),
        pp.blue,
    );
    if resp.clicked() {
        *custom = true;
        ui.close_menu();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::export::OutputDraft;

    #[test]
    fn remove_output_draft_keeps_min_one_and_clamps_editing() {
        let mut set = ExportSet::default();
        let mut editing = 0;
        assert!(!remove_output_draft(&mut set, &mut editing, 0));
        let second = OutputDraft {
            id: "out2".into(),
            ..Default::default()
        };
        set.outputs.push(second);
        editing = 1;
        assert!(remove_output_draft(&mut set, &mut editing, 0));
        assert_eq!(set.outputs.len(), 1);
        assert_eq!(editing, 0);
    }
}

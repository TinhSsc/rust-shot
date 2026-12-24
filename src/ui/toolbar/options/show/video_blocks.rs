use super::super::anchor;
use crate::core::export::{validate, Intermediate, Quality};
use crate::i18n::labels;
use crate::ui::toolbar::panels::{combo_row, section_card};
use crate::ui::toolbar::*;

pub(super) fn draft_dirty(a: &State) -> bool {
    a.video_draft_base
        .as_ref()
        .is_some_and(|base| *base != a.prefs.export.draft)
}

pub(super) fn summary_text(p: &Preferences, vi: bool) -> String {
    let t = crate::i18n::text(vi);
    let count = p.export.draft.enabled_count().max(1);
    let mut formats: Vec<&'static str> = Vec::new();
    let mut ratios: Vec<String> = Vec::new();
    for out in p.export.draft.enabled() {
        let format = out.encode.container.label();
        if !formats.contains(&format) {
            formats.push(format);
        }
        let ratio = crate::core::export::frame::output_ratio(out);
        let ratio = if ratio == "source" {
            t.source_frame.to_owned()
        } else if ratio == "custom" {
            crate::core::export::catalog::ratio_label(out.width, out.height)
        } else {
            ratio
        };
        if !ratios.contains(&ratio) {
            ratios.push(ratio);
        }
    }
    format!(
        "{} · {count} {} · {} · {}",
        t.per_recording,
        t.file_s,
        formats.join("/"),
        ratios.join(", ")
    )
}

pub(super) fn smoothness_card(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let mut cmd = None;
    section_card(
        ui,
        vi,
        Icon::Video,
        t.sec_smoothness,
        Some("video.smooth"),
        false,
        false,
        |ui| {
            anchor(ui, "video.top", |ui| source_rate_row(ui, a, pp, vi));
            anchor(ui, "video.quality", |ui| quality_row(ui, a, vi));
            intermediate_row(ui, a, vi);
            anchor(ui, "video.export", |ui| {
                ui.label(
                    RichText::new(summary_text(&a.prefs, vi))
                        .size(12.)
                        .color(pp.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(t.configure_export).clicked() {
                        cmd = Some(Command::OpenExport);
                    }
                });
            });
        },
    );
    cmd
}

fn source_rate_row(ui: &mut Ui, a: &mut State, pp: &theme::Palette, vi: bool) {
    let t = crate::i18n::text(vi);
    let fps = &mut a.prefs.video.fps;
    const PRESETS: [u32; 5] = [24, 30, 60, 120, 144];
    let custom = !PRESETS.contains(fps);
    let selected = if custom {
        t.source_rate_custom.to_owned()
    } else {
        format!("{fps} FPS")
    };
    ui.horizontal(|ui| {
        ui.label(t.source_rate);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let mut picked: Option<u32> = None;
            super::super::combo("source-rate")
                .selected_text(selected)
                .width(150.)
                .show_ui(ui, |ui| {
                    for f in PRESETS {
                        if ui.selectable_label(*fps == f, format!("{f} FPS")).clicked() {
                            picked = Some(f);
                        }
                    }
                    if ui.selectable_label(custom, t.source_rate_custom).clicked() && !custom {
                        picked = Some((*fps).clamp(24, 240).max(30));
                    }
                });
            if let Some(f) = picked {
                *fps = f.clamp(1, 240);
            }
        });
    });
    if custom {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label("FPS");
            ui.add(
                DragValue::new(&mut a.prefs.video.fps)
                    .range(1..=240)
                    .speed(1.),
            );
        });
    }
    if a.prefs.video.fps > 60 {
        ui.label(
            RichText::new(t.source_rate_hint)
                .size(11.)
                .color(pp.warning),
        );
    }
}

fn quality_row(ui: &mut Ui, a: &mut State, vi: bool) {
    let t = crate::i18n::text(vi);
    let current = a.prefs.export.draft.common_quality();
    let mut items: Vec<(Quality, String)> = Quality::all_quick()
        .into_iter()
        .map(|q| (q, q.label(vi).to_owned()))
        .collect();
    items.push((Quality::Custom, Quality::Custom.label(vi).to_owned()));
    let mut picked = current;
    combo_row(
        ui,
        "quick-quality",
        t.quick_quality,
        &mut picked,
        150.,
        items,
    );
    if picked != current {
        let fps = a.prefs.video.fps.max(1);
        a.prefs.export.draft.set_quality(None, picked, None, fps);
    }
}

fn intermediate_row(ui: &mut Ui, a: &mut State, vi: bool) {
    let t = crate::i18n::text(vi);
    let items = Intermediate::all()
        .into_iter()
        .map(|i| (i, i.label(vi).to_owned()))
        .collect();
    combo_row(
        ui,
        "intermediate",
        t.intermediate_quality,
        &mut a.prefs.video.intermediate,
        150.,
        items,
    );
    if a.prefs.video.intermediate != Intermediate::Fast {
        ui.label(
            RichText::new(t.intermediate_warning)
                .size(11.)
                .color(theme::panels(ui).warning),
        );
    }
}

pub(super) fn draft_bar(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    if !draft_dirty(a) {
        return None;
    }
    let t = crate::i18n::text(vi);
    let issues = validate::validate(&a.prefs.export.draft);
    let error = issues
        .iter()
        .find(|i| i.is_error())
        .map(|i| labels::issue_code(i.code, Language::from_vi(vi)));
    let mut cmd = None;
    Frame::new()
        .fill(pp.tab_active)
        .corner_radius(8.)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                RichText::new(t.export_draft_pending)
                    .size(12.)
                    .strong()
                    .color(pp.text),
            );
            if let Some(err) = &error {
                ui.label(RichText::new(err.as_str()).size(11.5).color(pp.danger));
            }
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let apply =
                        Button::new(RichText::new(t.apply).color(pp.on_accent)).fill(pp.blue);
                    if ui.add_enabled(error.is_none(), apply).clicked() {
                        a.video_draft_base = Some(a.prefs.export.draft.clone());
                        a.export.issues = issues.clone();
                        cmd = Some(Command::ExportApply);
                    }
                    if ui.button(t.cancel_2).clicked() {
                        cancel_export_draft(a);
                    }
                });
            });
        });
    ui.add_space(6.);
    cmd
}

pub(super) fn cancel_export_draft(a: &mut State) {
    if let Some(base) = &a.video_draft_base {
        a.prefs.export.draft = base.clone();
    }
    a.export.issues.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_export_draft_restores_snapshot_and_clears_issues() {
        let mut a = State::default();
        let baseline = a.prefs.export.draft.clone();
        a.video_draft_base = Some(baseline.clone());
        a.prefs.export.draft.outputs[0].width = 1280;
        a.export.issues = validate::validate(&a.prefs.export.draft);
        assert!(draft_dirty(&a));
        cancel_export_draft(&mut a);
        assert_eq!(a.prefs.export.draft, baseline);
        assert!(!draft_dirty(&a));
        assert!(a.export.issues.is_empty());
    }
}

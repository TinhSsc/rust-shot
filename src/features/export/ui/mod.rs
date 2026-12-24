mod advanced;
mod advanced_fields;
mod basic;
mod detail;
mod editor;
mod library;
mod menu;
mod output;
mod output_row;
mod paint;
mod preview;
mod state;
#[cfg(test)]
mod tests;

pub(crate) use super::{
    catalog, compose,
    probe::Load,
    validate::{self, Issue, Severity},
    AudioMode, Background, Codec, Composition, Container, Encoder, OutputDraft, Quality,
    RateControl, RunMode,
};
pub(crate) use crate::core::icons::Icon;
pub(crate) use crate::core::theme;
pub(crate) use crate::i18n::Language;
pub(crate) use crate::ui::toolbar::panels::combo;
pub(crate) use advanced::*;
pub(crate) use advanced_fields::*;
pub(crate) use basic::*;
pub(crate) use detail::*;
pub(crate) use editor::page;
pub(crate) use eframe::egui::*;
pub(crate) use library::*;
pub(crate) use menu::*;
pub(crate) use output::*;
pub(crate) use output_row::*;
pub(crate) use paint::*;
pub(crate) use preview::*;
pub(crate) use state::*;

pub(crate) fn vi(a: &Ctx) -> bool {
    a.prefs.lang == Language::Vi
}

pub(crate) fn render(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    if !matches!(a.export.view, ExportView::Detail | ExportView::Editor) {
        discard_detail(a);
    }
    match a.export.view {
        ExportView::Basic => basic(ui, a),
        ExportView::Advanced => advanced(ui, a),
        ExportView::Editor => editor::show(ui, a),
        ExportView::Library => library(ui, a),
        ExportView::Pick => pick(ui, a),
        ExportView::Detail => detail_page(ui, a),
        ExportView::Check => check(ui, a),
        ExportView::Preview => preview(ui, a),
    }
}

pub(crate) fn clamp_editing(a: &mut Ctx) {
    let len = a.prefs.export.draft.outputs.len().max(1);
    a.export.editing = a.export.editing.min(len - 1);
}

pub(crate) fn source_dims(a: &Ctx) -> Option<(u32, u32)> {
    a.bar_source()
        .map(|r| (r.w.max(1) as u32, r.h.max(1) as u32))
}

pub(crate) fn output_frame(a: &Ctx, index: usize) -> crate::core::export::frame::FrameSize {
    let out = &a.prefs.export.draft.outputs[index];
    crate::core::export::frame::output_size(out, source_dims(a))
}

pub(crate) fn output_size(a: &Ctx, index: usize) -> (u32, u32, u32) {
    let out = &a.prefs.export.draft.outputs[index];
    let (w, h) = output_frame(a, index).known().unwrap_or((1920, 1080));
    let fps = if out.fps_source {
        a.source_fps()
    } else {
        out.fps.max(1)
    };
    (w, h, fps)
}

pub(crate) fn open_editor(a: &mut Ctx, index: usize) {
    let draft = a.prefs.export.draft.outputs[index].clone();
    let from = a.export.view;
    a.export.staged = a.prefs.export.draft.outputs.clone();
    a.export.editor = Some(EditorState {
        index,
        draft,
        from,
        view_ratio: None,
        detail: false,
        grid: true,
        safe: false,
        drag: None,
    });
    a.export.editing = index;
    a.export.view = ExportView::Editor;
}

pub(crate) fn open_advanced(a: &mut Ctx, index: usize) {
    a.export.editing = index;
    a.export.adv = AdvGroup::Encode;
    a.export.view = ExportView::Advanced;
}

pub(crate) fn open_detail(a: &mut Ctx, index: usize, adding: bool) {
    let len = a.prefs.export.draft.outputs.len();
    if adding && len >= crate::features::export::MAX_OUTPUTS {
        return;
    }
    if !adding && index >= len {
        return;
    }
    a.export.detail_backup = Some(a.prefs.export.draft.outputs.clone());
    a.export.detail_adding = adding;
    if adding {
        let (id, suffix) = free_output_id(&a.prefs.export.draft.outputs);
        let mut draft = OutputDraft::default();
        draft.id = id;
        draft.file.suffix = suffix;
        draft.name = a.prefs.lang.text().custom.to_owned();
        draft.preset = "custom".into();
        draft.level = "custom".into();
        draft.quality = Quality::Custom;
        draft.width = 1920;
        draft.height = 1080;
        draft.ratio = "16:9".into();
        draft.follow_source = false;
        draft.fps = 30;
        draft.fps_source = false;
        a.prefs.export.draft.outputs.push(draft);
        a.export.detail_index = len;
        a.export.editing = len;
    } else {
        a.export.detail_index = index;
        a.export.editing = index;
    }
    a.export.view = ExportView::Detail;
}

pub(crate) fn free_output_id(outputs: &[OutputDraft]) -> (String, String) {
    let free = (1..)
        .map(|i| format!("out{i}"))
        .find(|id| {
            outputs
                .iter()
                .all(|o| o.id != *id && !o.file.suffix.eq_ignore_ascii_case(id))
        })
        .unwrap();
    (free.clone(), free)
}

pub(crate) fn discard_detail(a: &mut Ctx) {
    if let Some(backup) = a.export.detail_backup.take() {
        a.prefs.export.draft.outputs = backup;
        a.export.detail_adding = false;
        a.export.issues = validate::validate(&a.prefs.export.draft);
    }
}

pub(crate) fn cancel_detail(a: &mut Ctx) {
    discard_detail(a);
    a.export.view = ExportView::Basic;
    clamp_editing(a);
}

pub(crate) fn save_detail(a: &mut Ctx) {
    if a.export.detail_backup.take().is_some() {
        finish_output_change(a);
    }
}

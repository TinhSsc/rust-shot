mod advanced;
mod advanced_fields;
mod basic;
mod editor;
mod library;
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
    AudioMode, Background, Codec, Composition, Container, Encoder, Quality, RateControl, RunMode,
};
pub(crate) use crate::core::icons::Icon;
pub(crate) use crate::core::theme;
pub(crate) use crate::ui::toolbar::panels::combo;
pub(crate) use crate::i18n::Language;
pub(crate) use advanced::*;
pub(crate) use advanced_fields::*;
pub(crate) use basic::*;
pub(crate) use editor::page;
pub(crate) use eframe::egui::*;
pub(crate) use library::*;
pub(crate) use output::*;
pub(crate) use output_row::*;
pub(crate) use paint::*;
pub(crate) use preview::*;
pub(crate) use state::*;

pub(crate) fn vi(a: &Ctx) -> bool {
    a.prefs.lang == Language::Vi
}
pub(crate) fn tr<'a>(a: &Ctx, v: &'a str, e: &'a str) -> &'a str {
    if vi(a) {
        v
    } else {
        e
    }
}

pub(crate) fn render(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    match a.export.view {
        ExportView::Basic => basic(ui, a),
        ExportView::Advanced => advanced(ui, a),
        ExportView::Editor => editor::show(ui, a),
        ExportView::Library => library(ui, a),
        ExportView::Pick => pick(ui, a),
        ExportView::Check => check(ui, a),
        ExportView::Preview => preview(ui, a),
    }
}

pub(crate) fn clamp_editing(a: &mut Ctx) {
    let len = a.prefs.export.draft.outputs.len().max(1);
    a.export.editing = a.export.editing.min(len - 1);
}

pub(crate) fn output_size(a: &Ctx, index: usize) -> (u32, u32, u32) {
    let out = &a.prefs.export.draft.outputs[index];
    let (w, h) = if out.follow_source {
        a.bar_source()
            .map_or((1920, 1080), |r| (r.w.max(2) as u32, r.h.max(2) as u32))
    } else {
        (out.width.max(2), out.height.max(2))
    };
    let fps = if out.fps_source {
        a.source_fps()
    } else {
        out.fps.max(1)
    };
    (w, h, fps)
}

pub(crate) fn open_editor(a: &mut Ctx, index: usize) {
    let draft = a.prefs.export.draft.outputs[index].clone();
    let from = if a.export.view == ExportView::Advanced {
        ExportView::Advanced
    } else {
        ExportView::Basic
    };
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

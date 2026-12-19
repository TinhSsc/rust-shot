use super::*;

pub(crate) fn page(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    super::render(ui, a)
}

pub(crate) fn show(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let mut cmd = None;
    let Some(mut ed) = a.export.editor.take() else {
        a.export.view = ExportView::Basic;
        return None;
    };
    let count = a.prefs.export.draft.outputs.len().max(1);
    if ed.index >= count {
        ed.index = 0;
    }
    let wide = ui.available_width() > 560.;
    ui.spacing_mut().item_spacing = vec2(6., 4.);
    let mut keep = editor_header(ui, a, &mut ed, &mut cmd, &p, wide);
    editor_sync_staged(ui, a, &mut ed, count);
    let stage = editor_stage(ui, a, &mut ed, wide, &p);
    editor_canvases(ui, a, &mut ed, &p, &stage);
    editor_zoom_row(ui, a, &mut ed);
    editor_layout_row(ui, a, &mut ed, &mut cmd, wide, &stage);
    editor_detail_panel(ui, a, &mut ed, &mut cmd, &p, stage.src_size, stage.out);
    let commit = editor_footer(ui, a, &mut ed, &p, &stage, &mut keep);
    if ed.view_ratio.is_none() {
        nudge(ui, &mut ed, a);
    }
    if commit || !keep {
        a.export.large = false;
    }
    if commit {
        let i = ed.index.min(count - 1);
        ed.draft.sanitize();
        a.export.staged[i] = ed.draft.clone();
        a.prefs.export.draft.outputs = std::mem::take(&mut a.export.staged);
        a.prefs.export.draft.template.clear();
        a.export.issues = validate::validate(&a.prefs.export.draft);
        a.export.editing = i;
        a.export.view = ed.from;
    } else if !keep {
        a.export.staged.clear();
        a.export.view = ed.from;
    } else {
        a.export.editor = Some(ed);
    }
    cmd
}

fn editor_footer(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    p: &theme::Palette,
    stage: &Stage,
    keep: &mut bool,
) -> bool {
    let mut commit = false;
    ui.add_space((ui.available_height() - 42.).max(0.));
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(a.prefs.lang.text().reset_2).clicked() {
            reset(ed, stage.src_size, stage.out);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(
                    Button::new(RichText::new(a.prefs.lang.text().done).color(p.on_accent))
                        .fill(p.blue),
                )
                .clicked()
            {
                commit = true;
            }
            if ui.button(a.prefs.lang.text().cancel_2).clicked() {
                *keep = false;
            }
        });
    });
    commit
}

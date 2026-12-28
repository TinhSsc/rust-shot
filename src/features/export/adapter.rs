use super::ui::{self as ui, Action, Ctx};
use crate::ui::toolbar::{Command, State};
use eframe::egui::Ui;

pub fn open_output_detail(a: &mut State, index: usize, adding: bool) {
    let source_fps = a.source_fps();
    let bar_source = a.bar_source();
    let mut ctx = Ctx {
        prefs: &mut a.prefs,
        export: &mut a.export,
        source_fps,
        bar_source,
    };
    ui::open_detail(&mut ctx, index, adding);
}

pub fn add_menu_output(a: &mut State, key: &str) -> bool {
    let source_fps = a.source_fps();
    let bar_source = a.bar_source();
    let mut ctx = Ctx {
        prefs: &mut a.prefs,
        export: &mut a.export,
        source_fps,
        bar_source,
    };
    ui::add_output_from_menu(&mut ctx, key)
}

pub fn page(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let source_fps = a.source_fps();
    let bar_source = a.bar_source();
    let mut ctx = Ctx {
        prefs: &mut a.prefs,
        export: &mut a.export,
        source_fps,
        bar_source,
    };
    let cmd = ui::page(ui, &mut ctx).map(command);
    if a.video_draft_base.is_some() && a.export.view == crate::ui::toolbar::ExportView::Basic {
        a.group = 2;
    }
    cmd
}

fn command(action: Action) -> Command {
    match action {
        Action::ExportApply => Command::ExportApply,
        Action::ExportCancel => Command::ExportCancel,
        Action::PickExportDir(i) => Command::PickExportDir(i),
        Action::ExportPersist => Command::ExportPersist,
        Action::ExportImport => Command::ExportImport,
        Action::ExportExportJson => Command::ExportExportJson,
        Action::ExportCheck => Command::ExportCheck,
        Action::ExportPreview => Command::ExportPreview,
        Action::PickExportSource => Command::PickExportSource,
        Action::GrabExportSource => Command::GrabExportSource,
        Action::PickExportBackground(i) => Command::PickExportBackground(i),
    }
}

#[cfg(test)]
pub fn open_editor(a: &mut State, index: usize) {
    let source_fps = a.source_fps();
    let bar_source = a.bar_source();
    let mut ctx = Ctx {
        prefs: &mut a.prefs,
        export: &mut a.export,
        source_fps,
        bar_source,
    };
    ui::open_editor(&mut ctx, index);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::toolbar::ExportView;

    #[test]
    fn open_output_detail_opens_requested_index_in_exporter_view() {
        let mut a = State::default();
        a.prefs
            .export
            .draft
            .outputs
            .push(crate::core::export::OutputDraft {
                id: "out2".into(),
                name: "Second".into(),
                ..Default::default()
            });
        open_output_detail(&mut a, 1, false);
        assert_eq!(a.export.view, ExportView::Detail);
        assert_eq!(a.export.detail_index, 1);
        assert!(!a.export.detail_adding);
        assert_eq!(a.prefs.export.draft.outputs.len(), 2);
    }

    #[test]
    fn add_menu_output_adds_presets_until_max_outputs() {
        let mut a = State::default();
        assert!(add_menu_output(&mut a, "yt16"));
        assert!(add_menu_output(&mut a, "tt9"));
        assert_eq!(a.prefs.export.draft.outputs.len(), 3);
        assert!(!add_menu_output(&mut a, "sq11"));
        let ids: Vec<&str> = a
            .prefs
            .export
            .draft
            .outputs
            .iter()
            .map(|o| o.id.as_str())
            .collect();
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        assert_ne!(ids[0], ids[2]);
    }
}

use super::ui::{self as ui, Action, Ctx};
use crate::ui::toolbar::{Command, State};
use eframe::egui::Ui;

pub fn page(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let source_fps = a.source_fps();
    let bar_source = a.bar_source();
    let mut ctx = Ctx {
        prefs: &mut a.prefs,
        export: &mut a.export,
        source_fps,
        bar_source,
    };
    ui::page(ui, &mut ctx).map(command)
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

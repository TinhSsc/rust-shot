use crate::settings::preferences::Preferences;
pub(crate) use crate::ui::toolbar::{AdvGroup, EditorDrag, EditorState, ExportUi, ExportView};
use crate::Region;

pub struct Ctx<'a> {
    pub prefs: &'a mut Preferences,
    pub export: &'a mut ExportUi,
    pub source_fps: u32,
    pub bar_source: Option<Region>,
}

impl Ctx<'_> {
    pub fn source_fps(&self) -> u32 {
        self.source_fps
    }
    pub fn bar_source(&self) -> Option<Region> {
        self.bar_source
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ExportApply,
    ExportCancel,
    PickExportDir(usize),
    ExportPersist,
    ExportImport,
    ExportExportJson,
    ExportCheck,
    ExportPreview,
    PickExportSource,
    GrabExportSource,
    PickExportBackground(usize),
}

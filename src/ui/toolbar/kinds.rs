use crate::{Mode, Region};
use std::{path::PathBuf, sync::Arc, time::Instant};
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum ScopeKind {
    #[default]
    Region,
    Window,
    Screen,
    Monitor,
    Recent,
}
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Panel {
    #[default]
    None,
    Settings,
    Folders,
    Scope,
    More,
    Quit,
    StopAndHide,
    Audio,
    FolderMenu,
}
pub enum Command {
    Hide,
    OpenExport,
    ExportPersist,
    ExportApply,
    ExportCancel,
    ExportCheck,
    ExportPreview,
    ExportImport,
    ExportExportJson,
    PickExportDir(usize),
    PickExportSource,
    PickExportBackground(usize),
    GrabExportSource,
    StopAndHide,
    Quit,
    Snapshot,
    Start,
    Select(Region),
    Reset,
    Toggle,
    Stop,
    Open(PathBuf),
    Reveal(PathBuf),
    Copy(PathBuf),
    CopyPath(PathBuf),
    RetryDeferred(String),
    Remove(PathBuf),
    Pick(usize),
    SaveAs(Arc<image::RgbaImage>),
    CopyImage(Arc<image::RgbaImage>),
    Exit,
    RecoverVideo,
    Cancel,
}
pub enum ExportPayload {
    Set(crate::core::export::ExportSet),
    Templates(Vec<crate::core::export::UserTemplate>),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum AdvGroup {
    #[default]
    Encode,
    Audio,
    File,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportView {
    #[default]
    Basic,
    Advanced,
    Editor,
    Library,
    Pick,
    Check,
    Preview,
}
#[derive(Clone, Copy)]
pub struct EditorDrag {
    pub a: i8,
    pub b: i8,
    pub offset: [f32; 2],
    pub zoom: f32,
}
pub struct EditorState {
    pub index: usize,
    pub draft: crate::core::export::OutputDraft,
    pub from: ExportView,
    pub view_ratio: Option<(u32, u32)>,
    pub detail: bool,
    pub grid: bool,
    pub safe: bool,
    pub drag: Option<EditorDrag>,
}
pub struct ExportUi {
    pub view: ExportView,
    pub editing: usize,
    pub adv: AdvGroup,
    pub issues: Vec<crate::core::export::validate::Issue>,
    pub check: Option<crate::core::export::probe::CheckReport>,
    pub checking: bool,
    pub previews: Option<Vec<(String, std::sync::Arc<image::RgbaImage>)>>,
    pub previewing: bool,
    pub save_name: String,
    pub confirm_template: Option<String>,
    pub import_error: Option<String>,
    pub editor: Option<EditorState>,
    pub staged: Vec<crate::core::export::OutputDraft>,
    pub large: bool,
    pub source: Option<std::sync::Arc<image::RgbaImage>>,
    pub source_key: Option<String>,
    pub source_error: Option<String>,
    pub picking_source: bool,
    pub picking_bg: bool,
}
impl Default for ExportUi {
    fn default() -> Self {
        Self {
            view: ExportView::Basic,
            editing: 0,
            adv: AdvGroup::Encode,
            issues: Vec::new(),
            check: None,
            checking: false,
            previews: None,
            previewing: false,
            save_name: String::new(),
            confirm_template: None,
            import_error: None,
            editor: None,
            staged: Vec::new(),
            large: false,
            source: None,
            source_key: None,
            source_error: None,
            picking_source: false,
            picking_bg: false,
        }
    }
}
#[derive(Clone)]
pub struct NoticeRow {
    pub label: String,
    pub path: Option<PathBuf>,
    pub error: Option<String>,
    pub retry: Option<String>,
}
pub struct Notice {
    pub rows: Vec<NoticeRow>,
    pub title: String,
    pub message: String,
    pub error: bool,
    pub path: Option<PathBuf>,
    pub image: Option<Arc<image::RgbaImage>>,
    pub until: Instant,
    pub retry: Option<(Mode, Region)>,
    pub copy_failed: bool,
    pub save_failed: bool,
}

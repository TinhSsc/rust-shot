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
    Update,
    ShortcutSetup,
}
pub enum Command {
    Close,
    Hide,
    OpenExport(ExportView),
    OpenExportOutput(usize),
    AddExportPresetOutput(&'static str),
    AddExportCustomOutput,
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
    CopyText(String),
    RetryDeferred(String),
    Remove(PathBuf),
    Forget(PathBuf),
    Permanent(PathBuf),
    ClearHistory,
    Pick(usize),
    SaveAs(Arc<image::RgbaImage>),
    CopyImage(Arc<image::RgbaImage>),
    Exit,
    RecoverVideo,
    Cancel,
    Dismiss,
    RetrySave,
    RetryFfmpeg,
    FfmpegRemove,
    FfmpegReinstall,
    FfmpegUseCustom,
    FfmpegClearCustom,
    FfmpegPickPath,
    InstallUpdate,
    CheckUpdate,
    OpenUpdatePanel,
    OpenShortcuts,
    RestoreShortcuts,
    UninstallApp,
    SelfTest,
    OpenUrl(String),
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
    #[allow(dead_code)] // Giữ cho test i18n bảng chọn nền tảng cũ
    Pick,
    Detail,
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
    pub preview_gen: u64,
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
    pub detail_index: usize,
    pub detail_backup: Option<Vec<crate::core::export::OutputDraft>>,
    pub detail_adding: bool,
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
            preview_gen: 0,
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
            detail_index: 0,
            detail_backup: None,
            detail_adding: false,
        }
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    #[default]
    None,
    Effects,
    GeneralAdvanced,
    PhotoAdvanced,
    VideoAdvanced,
    AboutAdvanced,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsJump {
    pub section: SettingsSection,
    pub anchor: &'static str,
}
#[derive(Clone)]
pub struct NoticeRow {
    pub label: String,
    pub path: Option<PathBuf>,
    pub error: Option<String>,
    pub retry: Option<String>,
    pub profile: Option<String>,
    pub meta: Option<String>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NoticeKind {
    #[default]
    Success,
    Warning,
    Error,
    Decision,
    Pending,
    Update,
}
impl NoticeKind {
    pub fn priority(self) -> u8 {
        match self {
            Self::Pending => 5,
            Self::Decision => 4,
            Self::Error => 3,
            Self::Warning => 2,
            Self::Success | Self::Update => 1,
        }
    }
    pub fn is_success(self) -> bool {
        matches!(self, Self::Success | Self::Update)
    }
    pub fn collapses(self) -> bool {
        matches!(self, Self::Warning | Self::Error)
    }
}

pub struct Notice {
    pub id: u64,
    pub kind: NoticeKind,
    pub rows: Vec<NoticeRow>,
    pub title: String,
    pub message: String,
    pub error: bool,
    pub path: Option<PathBuf>,
    pub image: Option<Arc<image::RgbaImage>>,
    pub created: Instant,
    pub remaining: std::time::Duration,
    pub total: std::time::Duration,
    pub shown: std::time::Duration,
    pub count: u32,
    pub collapsed: bool,
    pub retry: Option<(Mode, Region)>,
    pub copy_failed: bool,
    pub save_failed: bool,
    pub progress: Option<(u64, Option<u64>)>,
    pub ffmpeg: bool,
    pub shortcuts: bool,
}

use super::kinds::*;
use super::paint::{
    animated_panel, animated_row_width, clear_panel_capture, panel_instant, PanelKey, PanelPaint,
    PanelSize,
};
use super::{overlay_windows_detailed, shortcuts, Failure};
use crate::core::clock::Snapshot;
use crate::settings::preferences::Preferences;
use crate::{Mode, Region};
use eframe::egui::*;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct State {
    pub prefs: Preferences,
    pub selection: Option<Region>,
    pub sources: crate::core::source::SourceGroup,
    pub mode: Mode,
    pub panel: Panel,
    pub section: bool,
    pub folded: bool,
    pub failed_video: Option<PathBuf>,
    pub recovering: bool,
    pub idle_since: Option<f64>,
    pub narrow: bool,
    /// Hysteresis strip đang rộng cho live strip khi quay (396 vào / 380 ra).
    pub live_wide: Option<bool>,
    /// Hysteresis strip chọn vùng (480 vào / 464 ra).
    pub selection_wide: Option<bool>,
    /// Lần mở NAV thủ công gần nhất (nút thu gọn, nút tròn, phím tắt Expand).
    /// Chặn tự thu gọn trong một khoảng sau khi người dùng chủ động mở.
    pub manual_open_at: Option<Instant>,
    pub selecting: bool,
    pub dragging: bool,
    pub scope_kind: ScopeKind,
    pub photo_scope: ScopeKind,
    pub video_scope: ScopeKind,
    pub scope_sub: Option<ScopeKind>,
    pub status: Option<Snapshot>,
    pub source: Option<Region>,
    pub export: ExportUi,
    pub update: crate::core::update::UpdateUi,
    pub update_from_about: bool,
    pub pending_update_panel: bool,
    pub ffmpeg_path: String,
    pub ffmpeg_confirm: Option<u8>,
    pub saving_progress: Option<(usize, usize)>,
    pub history: Vec<PathBuf>,
    pub last_saved: Option<PathBuf>,
    pub sessions: Vec<crate::core::session::SessionRecord>,
    pub notices: Vec<Notice>,
    pub group: usize,
    pub filter: usize,
    pub sc: shortcuts::ShortcutUi,
    pub sc_errors: [Option<Failure>; crate::core::shortcuts::COUNT],
    pub shortcuts_page: Option<fn(&mut Ui, &mut State) -> Option<Command>>,
    pub export_page: Option<fn(&mut Ui, &mut State) -> Option<Command>>,
    pub confirm: Option<PathBuf>,
    pub permanent: Option<PathBuf>,
    pub confirm_clear: bool,
    pub countdown: Option<u64>,
    pub processing: bool,
    pub processing_since: Option<Instant>,
    pub windows: Vec<(String, Region)>,
    /// HWND identity parallel to `windows`; 0 means no window identity.
    pub window_ids: Vec<u64>,
    /// Window identity picked from the scope list and not committed yet.
    pub pending_window: Option<u64>,
    /// Window identity of the current selection, kept only for Cửa sổ scope.
    pub selection_window: Option<u64>,
    pub photo_window: Option<u64>,
    pub moving_nav: bool,
    pub notice_at: Option<Instant>,
    pub notice_last: Option<Instant>,
    pub notice_hover: bool,
    pub notice_paused: bool,
    pub notice_next: u64,
    pub notice_seconds: u8,
    pub confirm_discard: Option<u64>,
    pub save_pending: bool,
    pub settings_search: String,
    pub settings_search_prev: Option<usize>,
    pub settings_jump: Option<SettingsJump>,
    pub video_draft_base: Option<crate::core::export::ExportSet>,
    pub session_mic: Option<bool>,
    pub session_system: Option<bool>,
    pub keyboard_anchor: Option<(i32, i32)>,
    pub keyboard_resize: bool,
    pub photo_draft: Option<Region>,
    pub audio_test: crate::platform::audio::AudioTest,
    pub mic_missing: bool,
    pub mic_error: bool,
    pub system_missing: bool,
    pub system_error: bool,
    pub mic_error_reason: Option<String>,
    pub system_error_reason: Option<String>,
    pub audio_level_mic: f32,
    pub audio_flash: Option<(bool, f64)>,
    pub source_missing: bool,
    pub capture_clean: bool,
}
pub(crate) use crate::core::layout::CLOSE_SLOT;
pub use crate::core::layout::{HEIGHT, INITIAL_WIDTH, MAX_WIDTH, WIDTH};
pub const EXPORT_GROUP: usize = 7;
pub const SHORTCUTS_GROUP: usize = 4;
pub const PHOTO_LOADING_DELAY: Duration = Duration::from_millis(150);
/// Khoảng chặn tự thu gọn sau khi người dùng mở NAV thủ công.
pub const MANUAL_FOLD_GUARD: Duration = Duration::from_secs(10);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Default,
    Selecting,
    Countdown,
    Processing,
    Notice,
    Recording,
    Paused,
    Saving,
    Exporting,
}
/// Hàng bố cục NAV đang hiển thị. Nguồn duy nhất để chọn hàm vẽ bố cục,
/// thay vì rải điều kiện `folded`/`recording_row()` tức thời ở nhiều nơi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavRow {
    Idle,
    Recording,
    Folded,
}
/// Strip cần hysteresis chiều rộng: live khi quay, chọn vùng ở idle Video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    Live,
    Selection,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PreflightSource {
    pub label: String,
    pub kind: String,
    pub area: Region,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PreflightOutput {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub audio: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Preflight {
    pub sources: Vec<PreflightSource>,
    pub outputs: Vec<PreflightOutput>,
    pub files: usize,
}

include!("state.rsinc");

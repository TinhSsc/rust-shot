use super::kinds::*;
use super::paint::{
    animated_panel, animated_width, panel_instant, PanelKey, PanelPaint, PanelSize,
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
    pub audio_test: crate::features::recording::audio::AudioTest,
}
pub(crate) use crate::core::layout::CLOSE_SLOT;
pub use crate::core::layout::{HEIGHT, INITIAL_WIDTH, MAX_WIDTH, WIDTH};
pub const EXPORT_GROUP: usize = 7;
pub const SHORTCUTS_GROUP: usize = 4;
pub const PHOTO_LOADING_DELAY: Duration = Duration::from_millis(150);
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
}
impl State {
    pub fn bar_source(&self) -> Option<Region> {
        self.selection.or(self.source)
    }
    pub fn clear_selection(&mut self, keep_source: bool) {
        if self.prefs.remember_area {
            if let Some(area) = self.selection.or(self.source) {
                self.prefs.area = Some(area);
            }
        }
        self.selection = None;
        self.photo_draft = None;
        self.selection_window = None;
        self.dragging = false;
        if !keep_source {
            self.source = None;
        }
    }
    pub fn export_large(&self) -> bool {
        self.panel == Panel::Settings
            && self.group == EXPORT_GROUP
            && self.export.view == ExportView::Editor
            && self.export.large
    }
    pub fn source_fps(&self) -> u32 {
        self.prefs.video.fps.max(1)
    }
    pub fn idle(prefs: Preferences) -> Self {
        let group = prefs
            .settings_page
            .min(super::options::PAGE_COUNT.saturating_sub(1));
        Self {
            mode: prefs.mode,
            group,
            selecting: true,
            prefs,
            ..Default::default()
        }
    }
    #[cfg(test)]
    pub fn ready(&mut self) {
        self.folded = false;
        self.panel = Panel::None;
        self.section = false;
        self.selecting = true;
    }
    pub fn confirm_open(&self) -> bool {
        matches!(self.panel, Panel::Quit | Panel::StopAndHide)
    }
    pub fn panel(&mut self, p: Panel) {
        let was_setup = self.panel == Panel::ShortcutSetup;
        self.panel = if self.panel == p { Panel::None } else { p };
        if was_setup && self.panel != Panel::ShortcutSetup {
            self.prefs.shortcuts_tour_done = true;
            self.sc.onboarding = false;
            self.sc.onboarding_done = false;
        }
        if self.panel != Panel::Settings {
            self.audio_test.cancel();
        }
        self.section = false;
        self.confirm = None;
        if self.panel == Panel::Scope {
            let detailed = overlay_windows_detailed();
            self.window_ids = detailed.iter().map(|(id, _, _)| *id).collect();
            self.windows = detailed
                .into_iter()
                .map(|(_, title, area)| (title, area))
                .collect();
            self.scope_sub = None;
        }
    }
    pub fn close_settings(&mut self) {
        if self.panel == Panel::Settings {
            self.panel = Panel::None;
            self.section = false;
            self.audio_test.cancel();
        }
    }
    pub fn phase(&self) -> Phase {
        if self.countdown.is_some() {
            return Phase::Countdown;
        }
        if let Some(s) = self.status {
            return if s.stopped {
                Phase::Saving
            } else if s.paused {
                Phase::Paused
            } else {
                Phase::Recording
            };
        }
        if self.processing {
            return Phase::Processing;
        }
        if self.notice_open() {
            return Phase::Notice;
        }
        if self.selecting {
            Phase::Selecting
        } else {
            Phase::Default
        }
    }
    pub fn restore_video(&mut self) {
        self.set_mode(Mode::Video);
        self.selecting = false;
        self.selection = self.source;
        self.dragging = false;
    }
    fn scope_for_mode(&self, mode: Mode) -> ScopeKind {
        match mode {
            Mode::Photo => self.photo_scope,
            Mode::Video => self.video_scope,
        }
    }
    fn store_scope_for_mode(&mut self, mode: Mode, kind: ScopeKind) {
        match mode {
            Mode::Photo => self.photo_scope = kind,
            Mode::Video => self.video_scope = kind,
        }
    }
    pub fn set_mode(&mut self, target: Mode) {
        if self.mode == target {
            return;
        }
        let old = self.mode;
        self.store_scope_for_mode(old, self.scope_kind);
        self.mode = target;
        self.scope_kind = self.scope_for_mode(target);
    }
    pub fn reset_scope(&mut self) {
        self.scope_kind = ScopeKind::Region;
        self.store_scope_for_mode(self.mode, ScopeKind::Region);
        self.pending_window = None;
        self.selection_window = None;
    }
    pub fn switch_mode(&mut self, target: Mode) {
        if self.panel == Panel::Scope {
            self.panel = Panel::None;
            self.scope_sub = None;
        }
        if target == self.mode {
            return;
        }
        let identity = self.selection_window.map(|id| id.to_string());
        match self.mode {
            Mode::Photo => {
                self.photo_draft = self.selection;
                self.photo_window = self.selection_window;
            }
            Mode::Video => {
                if let Some(r) = self.selection {
                    let kind = if identity.is_some() {
                        crate::core::source::SourceKind::Window
                    } else {
                        crate::core::source::SourceKind::Region
                    };
                    if self.sources.len() == 0 {
                        self.sources.add(kind, r, identity.clone());
                    } else if !self.prefs.video.multi_source {
                        self.sources.update_selected_source(r, identity.clone());
                    }
                }
            }
        }
        self.set_mode(target);
        match target {
            Mode::Photo => {
                self.selection = self.photo_draft;
                self.selection_window = self.photo_window;
            }
            Mode::Video => {
                let selected = self.sources.selected();
                self.selection = selected.map(|s| s.area);
                self.selection_window = selected
                    .and_then(|s| s.identity.as_deref())
                    .and_then(|id| id.parse::<u64>().ok());
            }
        }
    }
    pub fn starting(&self) -> bool {
        self.status
            .is_some_and(|s| !s.stopped && !s.paused && s.elapsed.is_zero())
    }
    pub fn recording_row(&self) -> bool {
        (self.status.is_some() && !self.starting()) || self.failed_video.is_some()
    }
    pub fn multi_region(&self) -> bool {
        self.mode == Mode::Video && self.prefs.video.multi_source
    }
    /// Turn multi-area video recording on or off. Enabling seeds the current
    /// selection as source A; disabling keeps the selected source as the single
    /// recording area and drops the rest of the group.
    pub fn set_multi_region(&mut self, on: bool) {
        if self.prefs.video.multi_source == on {
            return;
        }
        self.prefs.video.multi_source = on;
        if on {
            if self.mode == Mode::Video && self.sources.len() == 0 {
                if let Some(r) = self.selection {
                    let identity = self.selection_window.map(|id| id.to_string());
                    let kind = if identity.is_some() {
                        crate::core::source::SourceKind::Window
                    } else {
                        crate::core::source::SourceKind::Region
                    };
                    self.sources.add(kind, r, identity);
                }
            }
            self.sources.reset_history();
        } else {
            let selected = self.sources.selected().cloned();
            if let Some(source) = selected {
                self.selection = Some(source.area);
                self.selection_window = source
                    .identity
                    .as_deref()
                    .and_then(|id| id.parse::<u64>().ok());
            }
            self.sources.clear();
        }
    }
    /// Record a completed video selection. In multi-area mode every new
    /// selection becomes another source (A, B, C...); otherwise it replaces
    /// the single source.
    pub fn add_video_source(
        &mut self,
        kind: crate::core::source::SourceKind,
        area: Region,
        identity: Option<String>,
    ) {
        if self.prefs.video.multi_source {
            self.sources.add(kind, area, identity);
        } else if self.sources.selected().is_some() {
            self.sources.update_selected_source(area, identity);
        } else {
            self.sources.add(kind, area, identity);
        }
    }
    pub fn accept_region(&mut self, r: Region) -> bool {
        self.selection = Some(r);
        self.dragging = false;
        self.selecting = true;
        self.mode == Mode::Photo && self.can_start()
    }
    pub fn sync_processing(&mut self, active: bool, now: Instant) {
        if !active {
            self.processing_since = None;
        } else if !self.processing || self.processing_since.is_none() {
            self.processing_since = Some(now);
        }
        self.processing = active;
    }
    pub fn photo_loading(&self, now: Instant) -> bool {
        self.processing
            && self
                .processing_since
                .is_some_and(|since| now.saturating_duration_since(since) >= PHOTO_LOADING_DELAY)
    }
    pub fn photo_loading_delay(&self, now: Instant) -> Option<Duration> {
        if !self.processing {
            return None;
        }
        let since = self.processing_since?;
        let elapsed = now.saturating_duration_since(since);
        (elapsed < PHOTO_LOADING_DELAY).then(|| PHOTO_LOADING_DELAY - elapsed)
    }
    pub fn can_start(&self) -> bool {
        !self.dragging
            && self.countdown.is_none()
            && self.selection.is_some()
            && match self.mode {
                Mode::Photo => !self.processing && (self.status.is_none() || self.selecting),
                Mode::Video => self.status.is_none() && self.failed_video.is_none(),
            }
    }
    pub fn notice_open(&self) -> bool {
        self.panel == Panel::None
            && (self.visible_notice_index().is_some() || self.bell_count() > 0)
    }
    pub fn visible_notice_index(&self) -> Option<usize> {
        let mut best: Option<(usize, u8, Instant)> = None;
        for (i, n) in self.notices.iter().enumerate() {
            if n.collapsed {
                continue;
            }
            let p = n.kind.priority();
            let replace = match best {
                None => true,
                Some((_, bp, bc)) => p > bp || (p == bp && n.created < bc),
            };
            if replace {
                best = Some((i, p, n.created));
            }
        }
        best.map(|(i, _, _)| i)
    }
    pub fn visible_notice(&self) -> Option<&Notice> {
        self.visible_notice_index()
            .and_then(|i| self.notices.get(i))
    }
    pub fn visible_notice_mut(&mut self) -> Option<&mut Notice> {
        let i = self.visible_notice_index()?;
        self.notices.get_mut(i)
    }
    pub fn bell_count(&self) -> usize {
        self.notices.iter().filter(|n| n.collapsed).count()
    }
    pub fn tick_notices(&mut self, now: Instant, seconds: u8, paused: bool) {
        let reset_timer = self.notice_seconds != seconds;
        if reset_timer {
            self.notice_seconds = seconds;
            for n in &mut self.notices {
                if n.kind.is_success() && !n.collapsed {
                    n.total = std::time::Duration::from_secs(seconds.into());
                    n.remaining = n.total;
                }
            }
            self.notice_last = Some(now);
        }
        let dt = self.notice_last.map_or(std::time::Duration::ZERO, |last| {
            now.saturating_duration_since(last)
        });
        self.notice_last = Some(now);
        let frozen = paused
            || self.notice_hover
            || self.notice_paused
            || self.panel != Panel::None
            || self.moving_nav
            || self.confirm_open()
            || self.dragging
            || self.section;
        let mut remove = Vec::new();
        for (i, n) in self.notices.iter_mut().enumerate() {
            if n.collapsed || n.ffmpeg {
                continue;
            }
            if n.id == 0 {
                n.id = i as u64 + 1;
            }
            if frozen {
                continue;
            }
            n.shown += dt;
            if n.kind.collapses() && n.shown >= std::time::Duration::from_secs(8) {
                n.collapsed = true;
                continue;
            }
            if n.kind.is_success() {
                n.remaining = n.remaining.saturating_sub(dt);
                if n.remaining.is_zero() {
                    remove.push(i);
                }
            }
        }
        for i in remove.into_iter().rev() {
            self.notices.remove(i);
        }
    }
    pub fn trim_notices(&mut self, notices_enabled: bool) {
        if !notices_enabled {
            self.notices
                .retain(|n| !n.kind.is_success() && n.kind != NoticeKind::Decision);
        }
        let normal = self
            .notices
            .iter()
            .filter(|n| matches!(n.kind, NoticeKind::Success | NoticeKind::Warning))
            .count();
        if normal > 8 {
            if let Some(pos) = self
                .notices
                .iter()
                .position(|n| n.kind == NoticeKind::Success && !n.collapsed)
            {
                self.notices.remove(pos);
            }
        }
    }
    fn fold_eligible(&self) -> bool {
        !self.moving_nav
            && self.prefs.auto_fold
            && !self.prefs.pinned
            && !self.folded
            && self.phase() == Phase::Recording
            && !self.starting()
            && !self.selecting
            && !self.processing
            && self.panel == Panel::None
    }
    pub fn update_fold(&mut self, now: f64, interacting: bool) {
        if !self.fold_eligible() || interacting {
            self.idle_since = None;
        } else if now - *self.idle_since.get_or_insert(now) >= 3. {
            self.folded = true;
            self.idle_since = None;
        }
    }
    pub fn fold_delay(&self, now: f64) -> Option<Duration> {
        if !self.fold_eligible() {
            return None;
        }
        let since = self.idle_since?;
        Some(Duration::from_secs_f64((3. - (now - since)).clamp(0., 3.)))
    }
    pub(super) fn target_width(&self) -> f32 {
        CLOSE_SLOT
            + match (self.recording_row(), self.folded, self.narrow) {
                (true, true, _) => 206.,
                (true, false, _) => 398.,
                (false, true, _) => 124.,
                (false, false, true) => {
                    if self.mode == Mode::Photo {
                        228. + CLOSE_SLOT
                    } else {
                        324. + CLOSE_SLOT
                    }
                }
                (false, false, false) if self.mode == Mode::Photo => 406.,
                _ => WIDTH,
            }
    }
    pub fn panel_anchor(&self, width: f32) -> f32 {
        let w = width - CLOSE_SLOT;
        let folder = if self.recording_row() {
            303. + (w - 398.).max(0.)
        } else {
            312. + (w - 406.).clamp(-8., 96.)
        };
        match self.panel {
            Panel::Scope => {
                if self.narrow {
                    120.
                } else {
                    224.
                }
            }
            Panel::Audio => 267.,
            Panel::Update => 267.,
            Panel::More => w - 24. - if self.narrow { CLOSE_SLOT } else { 0. },
            Panel::FolderMenu if !self.narrow => folder,
            Panel::Settings if !self.narrow => folder + 36.,
            _ => width / 2.,
        }
        .clamp(0., width)
    }
    pub fn panel_width(&self) -> f32 {
        match self.panel {
            Panel::Settings if self.export_large() => 1040.,
            Panel::Settings => 580.,
            Panel::Audio | Panel::FolderMenu | Panel::More => 254.,
            Panel::Update => 420.,
            Panel::ShortcutSetup => 580.,

            Panel::Quit | Panel::StopAndHide => WIDTH,
            Panel::Scope => 318.,
            Panel::None if self.notice_open() => WIDTH,
            _ => 388.,
        }
    }
    pub fn panel_geometry(&self, ctx: &Context, width: f32) -> (f32, f32) {
        if self.panel == Panel::None && !self.notice_open() {
            if let Some(size) = ctx.data(|d| d.get_temp::<PanelSize>(Id::new("panel-size"))) {
                return (size.width, size.anchor);
            }
        }
        (self.panel_width(), self.panel_anchor(width))
    }
    pub fn panel_key(&self) -> PanelKey {
        if self.confirm_open() {
            return PanelKey {
                kind: 1,
                id: self.panel as u64,
                card: true,
            };
        }
        if self.panel != Panel::None {
            return PanelKey {
                kind: 2,
                id: self.panel as u64,
                card: false,
            };
        }
        if self.notice_open() {
            if let Some(notice) = self.visible_notice() {
                return PanelKey {
                    kind: 3,
                    id: notice.id,
                    card: true,
                };
            }
            return PanelKey {
                kind: 4,
                id: self.bell_count() as u64,
                card: true,
            };
        }
        PanelKey::NONE
    }
    pub fn dimensions(&self, ctx: &Context, limit: f32) -> (f32, f32) {
        let width = animated_width(
            ctx,
            self.target_width(),
            self.prefs.reduced_motion() || !self.prefs.effects.nav || self.moving_nav,
        )
        .min(limit.max(1.));
        let h = match self.panel {
            Panel::None if self.notice_open() => {
                if let Some(n) = self.visible_notice() {
                    if n.ffmpeg {
                        136.
                    } else {
                        let rows = n.rows.len();
                        if rows == 0 {
                            74.
                        } else {
                            124. + 38. * rows.min(5) as f32
                        }
                    }
                } else {
                    (46. + 24. * self.bell_count() as f32).max(74.)
                }
            }
            Panel::None => 0.,
            Panel::Quit | Panel::StopAndHide => 74.,
            Panel::More
                if self.narrow
                    && !self.folded
                    && self.status.is_none()
                    && self.countdown.is_none() =>
            {
                239.
            }
            Panel::More => 204.,
            Panel::Scope if self.scope_sub.is_none() => 306.,
            Panel::Settings if self.export_large() => 660.,
            Panel::Settings if self.group == 2 => 620.,
            Panel::Settings => 420.,
            Panel::Audio => self.audio_panel_height(),
            Panel::Update => 420.,
            Panel::ShortcutSetup => 560.,
            Panel::FolderMenu => 204.,
            Panel::Scope if self.scope_sub == Some(ScopeKind::Window) => {
                88. + 51. * self.windows.len().clamp(1, 5) as f32
            }
            Panel::Scope => 246.,
            _ => 356.,
        };
        let size = Id::new("panel-size");
        let open = h > 0.;
        let key = self.panel_key();
        let opened_card = open && key.card;
        let cached = ctx.data(|d| d.get_temp::<PanelSize>(size));
        let card = if open {
            opened_card
        } else {
            cached.is_some_and(|cached| cached.card)
        };
        let instant = panel_instant(
            self.prefs.reduced_motion() || self.moving_nav,
            card,
            self.prefs.effects.menus,
            self.prefs.effects.toast,
        );
        let fade = animated_panel(ctx, open, instant);
        let effects = if card {
            self.prefs.effects.toast
        } else {
            self.prefs.effects.menus
        };
        let h = ctx.data_mut(|d| {
            if open {
                d.insert_temp(
                    size,
                    PanelSize {
                        width: self.panel_width(),
                        anchor: self.panel_anchor(width),
                        height: h,
                        card: opened_card,
                    },
                );
                h
            } else if fade > 0. && effects && !self.prefs.reduced_motion() {
                if let Some(cached) = d.get_temp::<PanelSize>(size) {
                    cached.height
                } else {
                    h
                }
            } else {
                d.remove::<PanelSize>(size);
                d.remove::<PanelPaint>(Id::new("panel-paint"));
                h
            }
        });
        (width.round(), h)
    }
}

impl State {
    pub fn audio_panel_height(&self) -> f32 {
        let mut h = 46.;
        h += 32.;
        if self.prefs.video.mic {
            h += 26.;
        }
        h += 10.;
        h += 32.;
        if self.prefs.video.system_audio {
            h += 26.;
        }
        h += 10.;
        h += 32.;
        h += 14.;
        h
    }
}

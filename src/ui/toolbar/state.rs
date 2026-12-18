use super::kinds::*;
use super::paint::{animated_width, PanelPaint};
use super::{overlay_windows, shortcuts, Failure};
use crate::core::clock::Snapshot;
use crate::settings::preferences::Preferences;
use crate::{Mode, Region};
use eframe::egui::*;
use std::{path::PathBuf, time::Instant};
#[derive(Default)]
pub struct State {
    pub prefs: Preferences,
    pub selection: Option<Region>,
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
    pub scope_sub: Option<ScopeKind>,
    pub status: Option<Snapshot>,
    pub source: Option<Region>,
    pub export: ExportUi,
    pub saving_progress: Option<(usize, usize)>,
    pub history: Vec<PathBuf>,
    pub sessions: Vec<crate::core::session::SessionRecord>,
    pub notices: Vec<Notice>,
    pub group: usize,
    pub filter: usize,
    pub sc: shortcuts::ShortcutUi,
    pub sc_errors: [Option<Failure>; 5],
    pub shortcuts_page: Option<fn(&mut Ui, &mut State) -> Option<Command>>,
    pub export_page: Option<fn(&mut Ui, &mut State) -> Option<Command>>,
    pub confirm: Option<PathBuf>,
    pub countdown: Option<u64>,
    pub processing: bool,
    pub windows: Vec<(String, Region)>,
    pub flash: Option<Instant>,
    pub moving_nav: bool,
    pub notice_at: Option<Instant>,
}
pub(crate) use crate::core::layout::CLOSE_SLOT;
pub use crate::core::layout::{HEIGHT, INITIAL_WIDTH, MAX_WIDTH, WIDTH};
pub const EXPORT_GROUP: usize = 11;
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
        self.selection.or(self.source).or(self.prefs.area)
    }
    pub fn export_large(&self) -> bool {
        self.panel == Panel::Settings
            && self.group == EXPORT_GROUP
            && self.export.view == ExportView::Editor
            && self.export.large
    }
    pub fn source_fps(&self) -> u32 {
        self.prefs.video.fps.max(30)
    }
    pub fn idle(prefs: Preferences) -> Self {
        Self {
            mode: prefs.mode,
            selecting: true,
            prefs,
            ..Default::default()
        }
    }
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
        self.panel = if self.panel == p { Panel::None } else { p };
        self.section = false;
        self.confirm = None;
        if self.panel == Panel::Scope {
            self.windows = overlay_windows();
            self.scope_sub = None;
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
        self.mode = Mode::Video;
        self.selecting = false;
        self.selection = self.source;
        self.dragging = false;
    }
    pub fn starting(&self) -> bool {
        self.status
            .is_some_and(|s| !s.stopped && !s.paused && s.elapsed.is_zero())
    }
    pub fn recording_row(&self) -> bool {
        (self.status.is_some() && !self.starting()) || self.failed_video.is_some()
    }
    pub fn accept_region(&mut self, r: Region) -> bool {
        self.selection = Some(r);
        self.dragging = false;
        self.selecting = true;
        self.mode == Mode::Photo && self.can_start()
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
        !self.moving_nav && self.panel == Panel::None && !self.notices.is_empty()
    }
    pub fn update_fold(&mut self, now: f64, interacting: bool) {
        let eligible = !self.moving_nav
            && self.prefs.auto_fold
            && !self.prefs.pinned
            && !self.folded
            && self.phase() == Phase::Recording
            && !self.starting()
            && !self.selecting
            && !self.processing
            && self.panel == Panel::None
            && !interacting;
        if !eligible {
            self.idle_since = None;
        } else if now - *self.idle_since.get_or_insert(now) >= 3. {
            self.folded = true;
            self.idle_since = None;
        }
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

            Panel::Quit | Panel::StopAndHide => WIDTH,
            Panel::Scope => 318.,
            Panel::None if self.notice_open() => WIDTH,
            _ => 388.,
        }
    }
    pub fn panel_geometry(&self, ctx: &Context, width: f32) -> (f32, f32) {
        if self.panel == Panel::None && !self.notice_open() {
            if let Some((w, x, _)) =
                ctx.data(|d| d.get_temp::<(f32, f32, f32)>(Id::new("panel-size")))
            {
                return (w, x);
            }
        }
        (self.panel_width(), self.panel_anchor(width))
    }
    pub fn dimensions(&self, ctx: &Context, limit: f32) -> (f32, f32) {
        let width = animated_width(
            ctx,
            self.target_width(),
            self.prefs.reduce_motion || !self.prefs.effects.nav,
        )
        .min(limit.max(1.));
        let h = match self.panel {
            Panel::None if self.notice_open() => {
                let rows = self.notices.last().map_or(0, |n| n.rows.len());
                (46. + 26. * rows as f32).max(74.)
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
            Panel::Settings => 420.,
            Panel::Audio => 162.,
            Panel::FolderMenu => 204.,
            Panel::Scope if self.scope_sub == Some(ScopeKind::Window) => {
                88. + 51. * self.windows.len().clamp(1, 5) as f32
            }
            Panel::Scope => 246.,
            _ => 356.,
        };
        let size = Id::new("panel-size");
        let open = h > 0.;
        let tool = open && !self.confirm_open() && !self.notice_open();
        let fade = ctx.animate_bool_with_time(
            Id::new("panel-fade"),
            tool,
            if self.moving_nav
                || !self.prefs.effects.menus
                || self.prefs.reduce_motion
                || (open && !tool)
            {
                0.
            } else {
                0.14
            },
        );
        let h = ctx.data_mut(|d| {
            if tool {
                d.insert_temp(size, (self.panel_width(), self.panel_anchor(width), h));
            } else if !open
                && fade > 0.
                && !self.moving_nav
                && self.prefs.effects.menus
                && !self.prefs.reduce_motion
            {
                if let Some((_, _, old)) = d.get_temp::<(f32, f32, f32)>(size) {
                    return old;
                }
            } else {
                d.remove::<(f32, f32, f32)>(size);
                d.remove::<PanelPaint>(Id::new("panel-paint"));
            }
            h
        });
        (width.round(), h)
    }
}

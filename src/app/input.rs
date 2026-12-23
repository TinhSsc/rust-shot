use super::*;
use crate::ui::toolbar::{ExportView, Panel};
use eframe::egui::{self, Key};
impl App {
    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        if self.bar.moving_nav {
            return;
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            self.tips.dismiss();
            self.escape_key(ctx);
            return;
        }
        for k in [Key::F2, Key::F3] {
            if key(k) {
                if let Some(panel) = fixed_panel_for_key(k) {
                    self.bar.panel(panel);
                }
            }
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        if self.jobs.pending.is_none()
            && self.jobs.video.is_none()
            && (key(Key::Num1) || key(Key::Num2))
        {
            let target = if key(Key::Num1) {
                Mode::Photo
            } else {
                Mode::Video
            };
            self.bar.switch_mode(target);
            self.bar.folded = false;
            self.bar.selecting = self.jobs.video.is_none() || self.bar.mode == Mode::Photo;
        }
        if self.bar.selecting
            && self.bar.panel == Panel::None
            && self.jobs.pending.is_none()
            && !ctx.wants_keyboard_input()
        {
            self.region_keys(ctx);
        }
        if self.bar.mode == Mode::Video
            && self.bar.panel == Panel::None
            && ctx.input(|i| {
                i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::Key {
                            key: Key::Enter,
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                })
            })
        {
            self.execute(Command::Start);
        }
    }

    fn region_keys(&mut self, ctx: &egui::Context) {
        let mods = ctx.input(|i| i.modifiers);
        if mods.command || mods.ctrl {
            if self.bar.mode == Mode::Video
                && ctx.input(|i| i.key_pressed(Key::Z))
                && self.bar.sources.undo()
            {
                self.bar.selection = self.bar.sources.selected().map(|s| s.area);
            }
            if self.bar.mode == Mode::Video
                && ctx.input(|i| i.key_pressed(Key::Y))
                && self.bar.sources.redo()
            {
                self.bar.selection = self.bar.sources.selected().map(|s| s.area);
            }
            return;
        }
        if self.bar.mode == Mode::Video
            && (ctx.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)))
        {
            if let Some(id) = self.bar.sources.selected {
                if self.bar.sources.remove(id) {
                    self.bar.selection = self.bar.sources.selected().map(|s| s.area);
                }
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Tab)) {
            self.bar.keyboard_resize = !self.bar.keyboard_resize;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Space)) {
            if let Some(r) = self.bar.selection {
                self.bar.keyboard_anchor = Some((r.x, r.y));
                self.bar.keyboard_resize = true;
            }
            return;
        }
        let (dx, dy) = ctx.input(|i| {
            let mut dx = 0;
            let mut dy = 0;
            if i.key_pressed(Key::ArrowLeft) {
                dx -= 1;
            }
            if i.key_pressed(Key::ArrowRight) {
                dx += 1;
            }
            if i.key_pressed(Key::ArrowUp) {
                dy -= 1;
            }
            if i.key_pressed(Key::ArrowDown) {
                dy += 1;
            }
            (dx, dy)
        });
        if dx == 0 && dy == 0 {
            return;
        }
        let Some(r) = self.bar.selection else {
            return;
        };
        let screen = self.overlay.screen;
        if let Some(new_region) = region_key_move(
            r,
            screen,
            self.bar.keyboard_resize,
            self.bar.keyboard_anchor,
            dx,
            dy,
        ) {
            self.bar.selection = Some(new_region);
            if self.bar.mode == Mode::Video
                && self.jobs.video.is_none()
                && self.bar.sources.selected().is_some()
            {
                self.bar.sources.update_selected(new_region);
            }
        }
    }
}

pub(super) fn region_key_move(
    r: Region,
    screen: Region,
    keyboard_resize: bool,
    keyboard_anchor: Option<(i32, i32)>,
    dx: i32,
    dy: i32,
) -> Option<Region> {
    if keyboard_resize {
        let (ax, ay) = keyboard_anchor.unwrap_or((r.x, r.y));
        let mut cx = r.x + r.w;
        let mut cy = r.y + r.h;
        if (ax, ay) == (r.x, r.y) {
            cx = (cx + dx).clamp(ax + 2, screen.x + screen.w);
            cy = (cy + dy).clamp(ay + 2, screen.y + screen.h);
        } else {
            cx = (cx + dx).clamp(screen.x, (ax - 2).max(screen.x + 1));
            cy = (cy + dy).clamp(screen.y, (ay - 2).max(screen.y + 1));
        }
        Region::between((ax, ay), (cx, cy))
    } else {
        let nx = (r.x + dx).clamp(screen.x, screen.x + screen.w - r.w);
        let ny = (r.y + dy).clamp(screen.y, screen.y + screen.h - r.h);
        Some(Region { x: nx, y: ny, ..r })
    }
}

pub(super) fn fixed_panel_for_key(key: Key) -> Option<Panel> {
    match key {
        Key::F2 => Some(Panel::FolderMenu),
        Key::F3 => Some(Panel::Settings),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EscSnapshot {
    pub shortcuts_page: bool,
    pub capture_active: bool,
    pub confirm_all: bool,
    pub has_popover: bool,
    pub has_scope_sub: bool,
    pub has_pending: bool,
    pub panel: Panel,
    pub export_group: bool,
    pub export_view: ExportView,
    pub export_large: bool,
    pub section: bool,
    pub has_anchor: bool,
    pub selecting: bool,
    pub has_keyboard_anchor: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EscDecision {
    None,
    CaptureEscape,
    ClearConfirmAll,
    ClosePopover,
    CloseScopeSub,
    CancelPending,
    CloseExportLarge,
    CloseExportEditor,
    CloseExportView,
    CloseExportPanel,
    ClearSection,
    ClosePanel,
    RestoreAnchor,
    ClearKeyboardAnchor,
    CancelSelecting,
}

impl EscDecision {
    /// Spec priority layer (`spec/10-phim-tat.md`); 0 means bottom no-op layer.
    pub(super) fn layer(self) -> u8 {
        match self {
            Self::None => 0,
            Self::CaptureEscape | Self::ClearConfirmAll => 1,
            Self::ClosePopover | Self::CloseScopeSub => 2,
            Self::CancelPending => 3,
            Self::CloseExportLarge
            | Self::CloseExportEditor
            | Self::CloseExportView
            | Self::CloseExportPanel
            | Self::ClearSection
            | Self::ClosePanel => 4,
            Self::RestoreAnchor => 5,
            Self::ClearKeyboardAnchor | Self::CancelSelecting => 6,
        }
    }
}

/// Pure single-layer Esc decision. Order per spec:
/// 1 huy nhap phim/xac nhan -> 2 dong dropdown/menu -> 3 huy hen gio ->
/// 4 dong panel con -> 5 huy keo -> 6 huy chinh vung -> bottom no-op.
pub(super) fn esc_decide(s: &EscSnapshot) -> EscDecision {
    if s.shortcuts_page {
        if s.capture_active {
            return EscDecision::CaptureEscape;
        }
        if s.confirm_all {
            return EscDecision::ClearConfirmAll;
        }
        if s.has_popover {
            return EscDecision::ClosePopover;
        }
    }
    if s.panel == Panel::Scope && s.has_scope_sub {
        return EscDecision::CloseScopeSub;
    }
    if s.has_pending {
        return EscDecision::CancelPending;
    }
    if s.export_group {
        if s.export_view == ExportView::Editor {
            if s.export_large {
                return EscDecision::CloseExportLarge;
            }
            return EscDecision::CloseExportEditor;
        }
        if s.export_view != ExportView::Basic {
            return EscDecision::CloseExportView;
        }
        return EscDecision::CloseExportPanel;
    }
    if s.panel == Panel::Settings && s.section {
        return EscDecision::ClearSection;
    }
    if s.panel != Panel::None {
        return EscDecision::ClosePanel;
    }
    if s.has_anchor {
        return EscDecision::RestoreAnchor;
    }
    if s.selecting {
        if s.has_keyboard_anchor {
            return EscDecision::ClearKeyboardAnchor;
        }
        return EscDecision::CancelSelecting;
    }
    EscDecision::None
}

impl App {
    fn escape_key(&mut self, _ctx: &egui::Context) {
        let snap = EscSnapshot {
            shortcuts_page: self.bar.panel == Panel::Settings
                && self.bar.group == crate::ui::toolbar::SHORTCUTS_GROUP,
            capture_active: self.bar.sc.capture.is_some(),
            confirm_all: self.bar.sc.confirm_all,
            has_popover: self.bar.sc.popover.is_some(),
            has_scope_sub: self.bar.scope_sub.is_some(),
            has_pending: self.jobs.pending.is_some(),
            panel: self.bar.panel,
            export_group: self.bar.panel == Panel::Settings
                && self.bar.group == crate::ui::toolbar::EXPORT_GROUP,
            export_view: self.bar.export.view,
            export_large: self.bar.export.large,
            section: self.bar.section,
            has_anchor: self.anchor.is_some(),
            selecting: self.bar.selecting,
            has_keyboard_anchor: self.bar.keyboard_anchor.is_some(),
        };
        match esc_decide(&snap) {
            EscDecision::None | EscDecision::CaptureEscape => {}
            EscDecision::ClearConfirmAll => self.bar.sc.confirm_all = false,
            EscDecision::ClosePopover => {
                self.bar.sc.popover = None;
                self.bar.sc.retry_id = None;
            }
            EscDecision::CloseScopeSub => self.bar.scope_sub = None,
            EscDecision::CancelPending => {
                self.jobs.pending.take();
                self.bar.countdown = None;
                self.bar.selecting = true;
            }
            EscDecision::CloseExportLarge => self.bar.export.large = false,
            EscDecision::CloseExportEditor => {
                self.bar.export.editor = None;
                self.bar.export.view = ExportView::Advanced;
            }
            EscDecision::CloseExportView => self.bar.export.view = ExportView::Basic,
            EscDecision::CloseExportPanel => self.bar.panel = Panel::None,
            EscDecision::ClearSection => self.bar.section = false,
            EscDecision::ClosePanel => {
                self.bar.panel = Panel::None;
                self.bar.section = false;
            }
            EscDecision::RestoreAnchor => {
                if let Some((_, old)) = self.anchor.take() {
                    self.bar.selection = old;
                }
            }
            EscDecision::ClearKeyboardAnchor => {
                self.bar.keyboard_anchor.take();
            }
            EscDecision::CancelSelecting => {
                self.bar.keyboard_resize = false;
                self.bar.selecting = false;
                self.bar.sources.reset_history();
                if let Some((_, old)) = self.anchor.take() {
                    self.bar.selection = old;
                }
                if self.jobs.video.is_some() {
                    self.bar.restore_video();
                } else if let Some(r) = self.bar.sources.selected().map(|s| s.area) {
                    self.bar.selection = Some(r);
                } else {
                    self.bar.selection = self.bar.photo_draft;
                }
            }
        }
    }
}

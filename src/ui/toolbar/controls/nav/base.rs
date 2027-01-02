use super::super::super::motion;
use super::super::super::*;
use super::model::{fold_tip, resolve_state, NavTone};
use super::Nav;

pub(super) struct ButtonHit {
    pub(super) clicked: bool,
    pub(super) hovered: bool,
    pub(super) fg: Color32,
    pub(super) icon: Color32,
}

pub(super) struct ButtonSpec<'a> {
    pub(super) key: &'a str,
    pub(super) rect: Rect,
    pub(super) bg_rect: Rect,
    pub(super) tip: &'a str,
    pub(super) enabled: bool,
    pub(super) selected: bool,
    pub(super) loading: bool,
    pub(super) error: bool,
    pub(super) tone: NavTone,
    pub(super) radius: u8,
    pub(super) alpha: f32,
}

impl Nav<'_> {
    pub(crate) fn at(&self, x: f32) -> Pos2 {
        pos2(self.r.left() + x, self.r.center().y)
    }
    pub(crate) fn slot(&self, x: f32, w: f32) -> Rect {
        Rect::from_center_size(self.at(x), vec2(w, 32.))
    }
    pub(crate) fn red(&self) -> Color32 {
        self.p.danger
    }
    pub(crate) fn text(&self, x: f32, s: &str, size: f32, c: Color32) {
        self.ui
            .painter()
            .text(self.at(x), Align2::CENTER_CENTER, s, theme::strong(size), c);
    }
    pub(super) fn text_a(&self, x: f32, s: &str, size: f32, c: Color32, alpha: f32) {
        self.text(x, s, size, c.gamma_multiply(alpha));
    }
    pub(crate) fn line(&self, x: f32, alpha: f32) {
        let c = self.at(x);
        self.ui.painter().vline(
            c.x,
            c.y - 11. ..=c.y + 11.,
            Stroke::new(1_f32, self.p.divider.gamma_multiply(alpha)),
        );
    }
    pub(crate) fn interactive(&self, r: Rect, alpha: f32, enabled: bool) -> bool {
        enabled
            && !self.moving
            && alpha >= 0.5
            && self.ui.is_enabled()
            && self.r.expand(0.5).contains_rect(r)
            && self.r.contains(r.center())
    }
    pub(super) fn button(&mut self, spec: ButtonSpec) -> ButtonHit {
        let ctx = self.ui.ctx().clone();
        let id = Id::new(("nav", self.row, spec.key));
        let can = self.interactive(spec.rect, spec.alpha, spec.enabled);
        let visible = spec.alpha >= 0.5 && self.ui.is_enabled() && !self.moving;
        let res = if can {
            super::super::platform_describe(self.ui, spec.rect, spec.tip);
            let res = self
                .ui
                .interact(spec.rect, id, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, spec.tip));
            Some(res)
        } else if visible {
            super::super::platform_describe(self.ui, spec.rect, spec.tip);
            let res = self.ui.interact(spec.rect, id, Sense::hover());
            res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, false, spec.tip));
            Some(res)
        } else {
            None
        };
        let hovered = can && res.as_ref().is_some_and(|r| r.hovered());
        let pressed = can && res.as_ref().is_some_and(|r| r.is_pointer_button_down_on());
        let clicked = can && res.as_ref().is_some_and(|r| r.clicked());
        let state = resolve_state(
            spec.enabled,
            spec.selected,
            spec.loading,
            spec.error,
            hovered,
            pressed,
        );
        let visual = state.resolve(self.p, spec.tone);
        let instant = self.static_buttons || self.moving;
        let bg = motion::color(&ctx, id.with("bg"), visual.bg, instant || pressed);
        let fg = motion::color(&ctx, id.with("fg"), visual.fg, instant);
        let icon = motion::color(&ctx, id.with("icon"), visual.icon, instant);
        let bg = bg.gamma_multiply(spec.alpha);
        let fg = fg.gamma_multiply(spec.alpha);
        let icon = icon.gamma_multiply(spec.alpha);
        if bg.a() > 0 {
            self.ui.painter().rect_filled(spec.bg_rect, spec.radius, bg);
        }
        if let Some(res) = res.as_ref() {
            if res.has_focus() {
                self.ui.painter().rect_stroke(
                    spec.rect,
                    spec.radius,
                    Stroke::new(2_f32, self.p.focus.gamma_multiply(spec.alpha)),
                    StrokeKind::Inside,
                );
            }
            #[cfg(debug_assertions)]
            trace::button(spec.key, res);
        }
        ButtonHit {
            clicked,
            hovered,
            fg,
            icon,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tool(
        &mut self,
        key: &str,
        x: f32,
        icon: Icon,
        tip: &str,
        on: bool,
        enabled: bool,
        alpha: f32,
    ) -> bool {
        self.tool_angle(key, x, icon, tip, on, enabled, alpha, 0.0)
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tool_angle(
        &mut self,
        key: &str,
        x: f32,
        icon: Icon,
        tip: &str,
        on: bool,
        enabled: bool,
        alpha: f32,
        angle: f32,
    ) -> bool {
        self.tool_sized(key, x, 32., icon, tip, on, enabled, alpha, angle)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tool_sized(
        &mut self,
        key: &str,
        x: f32,
        width: f32,
        icon: Icon,
        tip: &str,
        on: bool,
        enabled: bool,
        alpha: f32,
        angle: f32,
    ) -> bool {
        let r = self.slot(x, width);
        let hit = self.button(ButtonSpec {
            key,
            rect: r,
            bg_rect: r,
            tip,
            enabled,
            selected: on,
            loading: false,
            error: false,
            tone: NavTone::Neutral,
            radius: 14,
            alpha,
        });
        #[cfg(debug_assertions)]
        trace::tool(icon, on, enabled && self.interactive(r, alpha, enabled));
        let instant = self.static_icons || self.moving || self.reduce;
        icon.paint_motion(
            self.ui,
            Id::new(("tool.icon", self.row, key)),
            r.center(),
            hit.icon,
            20.,
            hit.hovered,
            hit.clicked,
            angle,
            instant,
        );
        hit.clicked
    }
    pub(crate) fn spinner(&self, x: f32, alpha: f32) {
        self.spinner_at(self.at(x), 20., self.p.blue.gamma_multiply(alpha));
    }
    pub(crate) fn spinner_at(&self, center: Pos2, size: f32, color: Color32) {
        let angle = if self.motion_reduced {
            0.
        } else {
            crate::ui::repaint::rate(self.ui.ctx(), motion::SPINNER_FPS);
            self.ui.input(|i| i.time.fract() as f32) * std::f32::consts::TAU
        };
        Icon::Loader.paint_rotated(self.ui, center, color, size, angle);
    }
    /// Compact NAV: a single round button that shows the current state and
    /// expands the bar when clicked. Pause/Stop stay available via shortcuts.
    pub(crate) fn folded_circle(&mut self, a: &mut State) -> Option<Command> {
        use crate::core::clock::Stage;
        let p = self.p;
        let t = a.prefs.lang.text();
        let center = self.at(self.r.width() * 0.5);
        let r = Rect::from_center_size(center, vec2(40., 40.));
        let tip = fold_tip(t, true, true);
        let hit = self.button(ButtonSpec {
            key: "fold_circle",
            rect: r,
            bg_rect: r,
            tip: &tip,
            enabled: true,
            selected: false,
            loading: false,
            error: false,
            tone: NavTone::Neutral,
            radius: 20,
            alpha: 1.,
        });
        let stage = a.status.map(|s| s.stage);
        let (fill, mark) = match stage {
            Some(Stage::Paused) => (p.pause, p.on_danger),
            Some(Stage::Finishing | Stage::Exporting) => (p.well, p.blue),
            Some(_) => (p.danger, p.on_danger),
            None => (p.well, p.text),
        };
        let busy = matches!(stage, Some(Stage::Finishing | Stage::Exporting));
        {
            let painter = self.ui.painter();
            painter.circle_filled(center, 20., fill);
            if stage.is_none() || busy {
                painter.circle_stroke(center, 19., Stroke::new(1.5_f32, p.edge));
            }
            if hit.hovered {
                painter.circle_stroke(center, 21., Stroke::new(1.5_f32, p.blue));
            }
            match stage {
                Some(Stage::Paused) => {
                    painter.rect_filled(
                        Rect::from_center_size(center - vec2(4., 0.), vec2(4., 12.)),
                        2,
                        mark,
                    );
                    painter.rect_filled(
                        Rect::from_center_size(center + vec2(4., 0.), vec2(4., 12.)),
                        2,
                        mark,
                    );
                }
                Some(Stage::Finishing | Stage::Exporting) => {}
                Some(_) => {
                    painter.circle_filled(center, 6., mark);
                }
                None => {
                    painter.circle_stroke(center, 6., Stroke::new(2.0_f32, mark));
                }
            }
        }
        if busy {
            self.spinner(self.r.width() * 0.5, 1.);
        }
        if hit.clicked {
            a.expand_nav_manual();
        }
        None
    }

    pub(crate) fn fold(&mut self, a: &mut State) {
        let x = self.layout.fold_x();
        let enabled = a.countdown.is_none() && !a.starting();
        let t = a.prefs.lang.text();
        let tip = fold_tip(t, a.folded, enabled);
        let slot = self.slot(x, 32.);
        let hit = self.button(ButtonSpec {
            key: "fold",
            rect: slot,
            bg_rect: slot,
            tip: &tip,
            enabled,
            selected: false,
            loading: false,
            error: false,
            tone: NavTone::Neutral,
            radius: 14,
            alpha: 1.,
        });
        if hit.clicked {
            if a.folded {
                a.expand_nav_manual();
            } else {
                a.collapse_nav();
            }
            a.panel = Panel::None;
        }
        let instant = self.static_icons || self.moving || self.reduce;
        let target = if a.folded { 0. } else { 1. };
        let morph = motion::tween_to(
            self.ui.ctx(),
            Id::new(("nav.fold", self.row)),
            target,
            target,
            instant || !enabled,
        );
        Icon::paint_morph(
            self.ui,
            Icon::ChevronRight,
            Icon::ChevronLeft,
            morph,
            self.at(x),
            hit.icon,
            20.,
        );
    }
    pub(crate) fn utilities(&mut self, a: &mut State, x: f32, alpha: f32) {
        let t = a.prefs.lang.text();
        let open = a.panel == Panel::Settings;
        let instant = self.static_icons || self.moving || self.reduce;
        let gear = super::gear_angle(self.ui.ctx(), open, instant);
        for (dx, icon, tip, panel, key) in [
            (0., Icon::Folder, t.folders, Panel::FolderMenu, "folder"),
            (36., Icon::Settings, t.options, Panel::Settings, "settings"),
        ] {
            let angle = if panel == Panel::Settings { gear } else { 0. };
            if self.tool_angle(key, x + dx, icon, tip, a.panel == panel, true, alpha, angle) {
                a.panel(panel);
            }
            if panel == Panel::Settings && a.update.has_update() {
                let angle = if self.static_icons || self.moving || self.reduce {
                    0.
                } else {
                    crate::ui::repaint::rate(self.ui.ctx(), 30.);
                    let t = self.ui.input(|i| i.time) as f32;
                    0.2 * (t * 4.0).sin()
                };
                Icon::Download.paint_motion(
                    self.ui,
                    Id::new(("nav.update.badge", self.row)),
                    self.at(x + dx + 9.) + vec2(0., -9.),
                    self.p.blue.gamma_multiply(alpha),
                    10.,
                    false,
                    false,
                    angle,
                    self.static_icons || self.moving || self.reduce,
                );
            }
        }
    }
}

pub(in crate::ui::toolbar) fn gear_angle(ctx: &Context, open: bool, instant: bool) -> f32 {
    let target = if open { 1. } else { 0. };
    motion::tween_to(ctx, Id::new("nav.gear"), target, 0., instant).clamp(0., 1.)
        * std::f32::consts::FRAC_PI_2
}

pub(crate) fn record_tip(a: &State, t: &crate::i18n::Text) -> String {
    let regions = a.sources.len();
    let groups = if a.prefs.video.multi_source && regions > 1 {
        match a.prefs.sources {
            crate::core::source::SourceMode::Separate => regions,
            crate::core::source::SourceMode::Both => regions + 1,
            _ => 1,
        }
    } else {
        1
    };
    let count = a.prefs.export.draft.enabled_count() * groups;
    let fps = a.source_fps();
    let shortcut = super::model::shortcut_suffix(
        a,
        if a.mode == Mode::Video {
            crate::core::shortcuts::Id::Record
        } else {
            crate::core::shortcuts::Id::Shot
        },
    );
    if count > 1 {
        format!("{} · {count} {} · {fps} fps{shortcut}", t.record, t.files)
    } else {
        format!("{} · {fps} fps{shortcut}", t.record)
    }
}

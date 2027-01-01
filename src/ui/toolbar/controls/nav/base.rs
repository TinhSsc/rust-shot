use super::super::super::motion;
use super::super::super::*;
use super::Nav;

pub(super) struct ButtonHit {
    pub(super) clicked: bool,
    pub(super) hovered: bool,
    pub(super) fg: Color32,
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
    #[allow(clippy::too_many_arguments)]
    pub(super) fn button_visual(
        &mut self,
        key: &str,
        r: Rect,
        bg_rect: Rect,
        tip: &str,
        enabled: bool,
        active: bool,
        active_bg: Color32,
        idle_bg: Color32,
        radius: u8,
        alpha: f32,
    ) -> ButtonHit {
        let ctx = self.ui.ctx().clone();
        let id = Id::new(("nav", key));
        let can = self.interactive(r, alpha, enabled);
        let res = if can {
            super::super::platform_describe(self.ui, r, tip);
            let res = self
                .ui
                .interact(r, id, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tip));
            Some(res)
        } else {
            None
        };
        let hovered = res.as_ref().is_some_and(|r| r.hovered());
        let pressed = res.as_ref().is_some_and(|r| r.is_pointer_button_down_on());
        let clicked = res.as_ref().is_some_and(|r| r.clicked());
        let base = if active { active_bg } else { idle_bg };
        let lift = if pressed {
            0.23
        } else if hovered {
            0.09
        } else {
            0.
        };
        let target_bg = if lift > 0. && base == Color32::TRANSPARENT {
            self.p
                .text
                .gamma_multiply(if pressed { 0.14 } else { 0.07 })
        } else if lift > 0. {
            base.lerp_to_gamma(self.p.text, lift)
        } else {
            base
        };
        let instant = self.static_buttons || self.moving;
        let bg = motion::color(&ctx, id.with("bg"), target_bg, instant || pressed);
        let fg_target = if !enabled {
            self.p.muted
        } else if active || hovered {
            self.p.blue
        } else {
            self.p.text
        };
        let fg = motion::color(&ctx, id.with("fg"), fg_target, instant);
        let bg = bg.gamma_multiply(alpha);
        let fg = fg.gamma_multiply(alpha);
        if bg.a() > 0 {
            self.ui.painter().rect_filled(bg_rect, radius, bg);
        }
        if let Some(res) = res.as_ref() {
            if res.has_focus() {
                self.ui.painter().rect_stroke(
                    r,
                    radius,
                    Stroke::new(2_f32, self.p.focus.gamma_multiply(alpha)),
                    StrokeKind::Inside,
                );
            }
            #[cfg(debug_assertions)]
            trace::button(key, res);
        }
        ButtonHit {
            clicked,
            hovered,
            fg,
        }
    }
    pub(crate) fn button(&mut self, key: &str, r: Rect, tip: &str) -> bool {
        self.button_visual(
            key,
            r,
            r,
            tip,
            true,
            false,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            14,
            1.,
        )
        .clicked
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
        let r = self.slot(x, 32.);
        let hit = self.button_visual(
            key,
            r,
            r,
            tip,
            enabled,
            on,
            self.p.well,
            Color32::TRANSPARENT,
            14,
            alpha,
        );
        #[cfg(debug_assertions)]
        trace::tool(icon, on, enabled && self.interactive(r, alpha, enabled));
        let instant = self.static_icons || self.moving || self.reduce;
        icon.paint_motion(
            self.ui,
            Id::new(("tool.icon", key)),
            r.center(),
            hit.fg,
            20.,
            hit.hovered,
            hit.clicked,
            angle,
            instant,
        );
        hit.clicked
    }
    pub(crate) fn spinner(&self, x: f32, alpha: f32) {
        let angle = if self.motion_reduced {
            0.
        } else {
            crate::ui::repaint::rate(self.ui.ctx(), motion::SPINNER_FPS);
            self.ui.input(|i| i.time.fract() as f32) * std::f32::consts::TAU
        };
        Icon::Loader.paint_rotated(
            self.ui,
            self.at(x),
            self.p.blue.gamma_multiply(alpha),
            20.,
            angle,
        );
    }
    pub(crate) fn fold(&mut self, a: &mut State) {
        let x = self.layout.fold_x();
        let enabled = a.countdown.is_none() && !a.starting();
        let tip = if a.folded {
            a.prefs.lang.text().expand
        } else {
            a.prefs.lang.text().collapse
        };
        let slot = self.slot(x, 32.);
        let hit = self.button_visual(
            "fold",
            slot,
            slot,
            tip,
            enabled,
            false,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            14,
            1.,
        );
        if hit.clicked {
            a.folded = !a.folded;
            a.panel = Panel::None;
            a.idle_since = None;
        }
        let instant = self.static_icons || self.moving || self.reduce;
        let target = if a.folded { 0. } else { 1. };
        let t = motion::tween_to(self.ui.ctx(), Id::new("nav.fold"), target, target, instant);
        let color = self.p.text.gamma_multiply(if enabled { 1. } else { 0.35 });
        Icon::paint_morph(
            self.ui,
            Icon::ChevronRight,
            Icon::ChevronLeft,
            t,
            self.at(x),
            color,
            20.,
        );
    }
    pub(crate) fn utilities(&mut self, a: &mut State, x: f32, alpha: f32) {
        let t = a.prefs.lang.text();
        let open = if a.panel == Panel::Settings { 1. } else { 0. };
        let instant = self.static_icons || self.moving || self.reduce;
        let gear = motion::tween_to(self.ui.ctx(), Id::new("gear.turn"), open, 0., instant)
            * std::f32::consts::FRAC_PI_2;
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
                    Id::new("nav.update.badge"),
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
    if count > 1 {
        format!("{} · {count} {}", t.record, t.files)
    } else {
        t.record.to_owned()
    }
}

use super::super::super::*;
use super::base::ButtonSpec;
use super::model::{
    mic_icon, reset_tip, scope_icon, scope_label, scope_label_width, scope_tip, NavTone,
};
use super::Nav;
use super::NavLayout;

/// Label starts after the 20px icon.
pub(in crate::ui::toolbar) const SCOPE_TEXT_X: f32 = 38.;
/// Left edge of the labelled slot (icon pad inside the pill).
pub(in crate::ui::toolbar) const SCOPE_SLOT_LEFT: f32 = 4.;
/// Widest labelled slot before falling back to icon-only; labels are never
/// truncated — the tooltip carries the full name instead.
pub(in crate::ui::toolbar) const SCOPE_SLOT_MAX_W: f32 = 92.;

pub(super) struct ActionFlags {
    pub(super) ready: bool,
    pub(super) photo_busy: bool,
    pub(super) photo_loading: bool,
    pub(super) video: bool,
}

impl Nav<'_> {
    pub(super) fn record_rect(&self, x: f32, extra: f32) -> Rect {
        let (left, width) = if extra <= 60. {
            (x + 96., (extra - 10.).clamp(0., 50.))
        } else {
            let t = ((extra - 60.) / 36.).clamp(0., 1.);
            (x + 96. - 6. * t, 50. + 24. * t)
        };
        Rect::from_center_size(
            pos2(self.r.left() + left + width * 0.5, self.r.center().y),
            vec2(width, 36.),
        )
    }

    pub(crate) fn idle(&mut self, a: &mut State) -> Option<Command> {
        self.row = 0;
        self.layout = NavLayout::new(self.r.width(), a.narrow);
        // Strip chọn vùng theo hysteresis quanh 480: không đổi bố cục khi
        // chiều rộng đang chuyển động qua lại quanh ngưỡng.
        let wide = a.selecting && a.strip_wide(Strip::Selection, self.r.width());
        // Đang kéo viền để chỉnh vùng vẫn giữ strip chọn vùng (không rơi về
        // NAV rảnh cũ); nút Quay mờ và Phạm vi hiện vòng quay đang chỉnh.
        if a.mode == Mode::Video
            && wide
            && (a.can_start() || a.dragging)
            && !a.starting()
            && !a.folded
        {
            return self.selection_strip(a);
        }
        let (video, ready) = self.idle_tabs(a);
        let narrow = a.narrow;
        let x = self.layout.idle_base_x(narrow);
        let photo_busy = !video && (a.processing || a.countdown.is_some());
        let photo_loading = !video && a.photo_loading(std::time::Instant::now());
        let scope_ready = ready || (!video && a.processing);
        let mut cmd = self.idle_scope(a, x, photo_busy, scope_ready);
        let extra = self.layout.extra;
        cmd = self
            .idle_record_button(
                a,
                x,
                ActionFlags {
                    ready,
                    photo_busy,
                    photo_loading,
                    video,
                },
                extra,
            )
            .or(cmd);
        let line_x = self.layout.line_x();
        if video && !narrow {
            let record_right = self.record_rect(x, extra).right();
            let gap = line_x - record_right;
            let mic_alpha = ((gap - 20.) / 8.).clamp(0., 1.);
            let mic_on = a.session_mic.unwrap_or(a.prefs.video.mic);
            let icon = mic_icon(mic_on, !a.mic_missing, a.mic_error);
            let enabled = !a.starting() && a.countdown.is_none();
            if mic_alpha > 0.01
                && self.tool(
                    "mic",
                    self.layout.mic_x(),
                    icon,
                    a.prefs.lang.text().audio,
                    a.panel == Panel::Audio,
                    enabled,
                    mic_alpha,
                )
            {
                a.panel(Panel::Audio);
            }
        }
        if !narrow {
            let alpha = self.layout.alpha(350. + self.layout.shift);
            if alpha > 0.01 {
                self.line(line_x, alpha);
                self.utilities(a, self.layout.utilities_x(), alpha);
            }
        }
        let more_alpha = if narrow && !a.folded && !photo_busy && !(a.mode == Mode::Photo && ready)
        {
            ((self.layout.w - 216.) / 16.).clamp(0., 1.)
        } else {
            0.
        };
        if more_alpha > 0.01
            && self.tool(
                "more",
                self.layout.more_x(),
                Icon::More,
                a.prefs.lang.text().more,
                a.panel == Panel::More,
                true,
                more_alpha,
            )
        {
            a.panel(Panel::More);
        }
        self.fold(a);
        cmd
    }

    fn idle_tabs(&mut self, a: &mut State) -> (bool, bool) {
        let t = a.prefs.lang.text();
        let p = self.p;
        let layout = self.layout;
        let mode_at_start = a.mode;
        let video = mode_at_start == Mode::Video;
        let instant = self.reduce || self.moving;
        let tab_target = if video { 1. } else { 0. };
        let tab_pos = motion::tween_to(
            self.ui.ctx(),
            Id::new("nav.tab.pos"),
            tab_target,
            tab_target,
            instant,
        );
        let expand = layout.expand;
        let step = 36. + 50. * expand;
        let center = 25. + 29. * expand;
        let size = 32. + 52. * expand;
        let pill_x = center + tab_pos * step;
        let group_left = center - size * 0.5;
        let group_right = center + step + size * 0.5;
        let group = Rect::from_center_size(
            self.at((group_left + group_right) * 0.5),
            vec2(group_right - group_left, 32.),
        );
        self.ui
            .painter()
            .rect_filled(group, theme::PILL_RADIUS, p.well.gamma_multiply(0.5));
        self.ui.painter().rect_stroke(
            group,
            theme::PILL_RADIUS,
            Stroke::new(1_f32, p.edge.gamma_multiply(0.6)),
            StrokeKind::Inside,
        );
        self.ui.painter().rect_filled(
            self.slot(pill_x, size).expand2(vec2(0., expand)),
            theme::PILL_RADIUS,
            p.tab_active,
        );
        for (i, mode, icon, label, tip, key) in [
            (0., Mode::Photo, Icon::Camera, t.photo, t.drag, "photo"),
            (1., Mode::Video, Icon::Video, t.video, t.drag_video, "video"),
        ] {
            let x = center + i * step;
            let weight = if i == 0. { 1. - tab_pos } else { tab_pos };
            let enabled = !a.starting() && a.countdown.is_none();
            let tab_slot = self.slot(x, size);
            let hit = self.button(ButtonSpec {
                key,
                rect: tab_slot,
                bg_rect: tab_slot,
                tip,
                enabled,
                selected: false,
                loading: false,
                error: false,
                tone: NavTone::Neutral,
                radius: theme::CONTROL_RADIUS,
                alpha: 1.,
            });
            let c = if !enabled {
                p.muted
            } else if weight <= 0.001 {
                p.text
            } else if weight >= 0.999 {
                p.blue
            } else {
                p.text.lerp_to_gamma(p.blue, weight)
            };
            if hit.clicked {
                a.switch_mode(mode);
                a.expand_nav_manual();
                a.selecting = true;
            }
            #[cfg(debug_assertions)]
            trace::tool(
                icon,
                a.mode == mode_at_start,
                enabled && self.interactive(tab_slot, 1., true),
            );
            let instant_icons = self.static_icons || self.moving || self.reduce;
            icon.paint_motion(
                self.ui,
                Id::new(("nav.mode.icon", key)),
                self.at(x - 23. * expand),
                c,
                20.,
                hit.hovered,
                false,
                0.,
                instant_icons,
            );
            let label_t = ((expand - 0.86) / 0.14).clamp(0., 1.);
            if label_t > 0.01 {
                let slot = self.slot(x, size);
                let painter = self.ui.painter().with_clip_rect(slot);
                painter.text(
                    self.at(x + 11. * expand),
                    Align2::CENTER_CENTER,
                    label,
                    theme::strong(14.),
                    c.gamma_multiply(label_t),
                );
            }
        }
        (a.mode == Mode::Video, a.can_start())
    }

    fn idle_scope(
        &mut self,
        a: &mut State,
        x: f32,
        photo_busy: bool,
        ready: bool,
    ) -> Option<Command> {
        let t = a.prefs.lang.text();
        let mut cmd = None;
        if !photo_busy && self.layout.alpha(x + 56.) > 0.01 {
            self.scope_button(a, t, x);
        }
        let reset_alpha = if photo_busy
            || (!ready && !a.narrow && !a.folded && !a.starting() && a.countdown.is_none())
        {
            0.
        } else {
            self.layout.alpha(x + 89.)
        };
        if reset_alpha > 0.01 {
            let tip = reset_tip(t, ready);
            if self.tool(
                "reset",
                x + 73.,
                Icon::Reset,
                &tip,
                false,
                ready,
                reset_alpha,
            ) {
                cmd = Some(Command::Reset);
            }
        }
        cmd
    }

    fn scope_button(&mut self, a: &mut State, t: &crate::i18n::Text, x: f32) {
        let alpha = self.layout.alpha(x + 56.);
        self.line(x, alpha);
        let kind = scope_icon(a);
        let ready = a.can_start();
        let showable = !ready && !a.narrow && !a.folded && !a.starting() && a.countdown.is_none();
        // The pill grows to fit the full label (never truncated); past the
        // slot cap the button falls back to icon-only.
        let label_w = if showable {
            scope_label_width(self.ui, &scope_label(a, t), self.p.text)
        } else {
            0.
        };
        let width = SCOPE_TEXT_X + label_w + 6. - SCOPE_SLOT_LEFT;
        let labelled = showable && label_w > 0. && width <= SCOPE_SLOT_MAX_W;
        let scope = if labelled {
            self.slot(x + SCOPE_SLOT_LEFT + width * 0.5, width)
        } else {
            self.slot(x + 32., 48.)
        };
        let selected = a.panel == Panel::Scope
            || a.dragging
            || (a.multi_region() && a.sources.len() > 1)
            || matches!(
                a.scope_kind,
                ScopeKind::Window | ScopeKind::Monitor | ScopeKind::Screen | ScopeKind::Recent
            );
        let enabled = !a.starting() && a.countdown.is_none();
        let mut tip = scope_tip(a, t);
        if a.dragging {
            tip = format!("{tip} · {}", t.adjusting_area);
        } else if a.scope_kind == ScopeKind::Region {
            tip = format!("{tip} · {}", t.drag_to_define_the_area);
        }
        if a.source_missing {
            tip = format!("{tip} · {}", t.source_missing);
        }
        let hit = self.button(ButtonSpec {
            key: "scope",
            rect: scope,
            bg_rect: scope,
            tip: &tip,
            enabled,
            selected,
            loading: false,
            error: a.source_missing,
            tone: NavTone::Neutral,
            radius: theme::CONTROL_RADIUS,
            alpha,
        });
        if hit.clicked {
            a.panel(Panel::Scope);
        }
        if !selected && alpha > 0.01 {
            self.ui.painter().rect_stroke(
                scope.shrink(0.5),
                theme::CONTROL_RADIUS,
                Stroke::new(1_f32, self.p.edge.gamma_multiply(0.7 * alpha)),
                StrokeKind::Inside,
            );
        }
        let instant_icons = self.static_icons || self.moving || self.reduce;
        if a.dragging {
            self.spinner_at(self.at(x + 25.), 20., hit.icon);
        } else {
            kind.paint_motion(
                self.ui,
                Id::new(("nav.scope.icon", self.row)),
                self.at(x + 25.),
                hit.icon,
                20.,
                hit.hovered,
                hit.clicked,
                0.,
                instant_icons,
            );
        }
        if labelled {
            let mut job = eframe::egui::text::LayoutJob::simple_singleline(
                scope_label(a, t),
                theme::strong(13.),
                hit.fg,
            );
            job.wrap.max_width = f32::INFINITY;
            let galley = self.ui.painter().layout_job(job);
            let painter = self.ui.painter().with_clip_rect(scope);
            painter.galley(
                pos2(x + SCOPE_TEXT_X, scope.center().y - galley.size().y * 0.5),
                galley,
                hit.fg,
            );
        } else {
            Icon::ChevronDown.paint_motion(
                self.ui,
                Id::new(("nav.scope.chevron", self.row)),
                self.at(x + 46.),
                hit.icon,
                14.,
                hit.hovered,
                false,
                0.,
                instant_icons,
            );
        }
    }
}

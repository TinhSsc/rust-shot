use super::super::super::motion;
use super::super::super::*;
use super::{Nav, NavLayout};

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
        self.layout = NavLayout::new(self.r.width(), a.narrow);
        if a.mode == Mode::Video
            && a.selecting
            && a.panel != Panel::Scope
            && a.can_start()
            && !a.starting()
            && !a.folded
            && self.r.width() >= 480.
        {
            return self.selection_strip(a);
        }
        let (video, ready) = self.idle_tabs(a);
        let narrow = a.narrow;
        let x = self.layout.idle_base_x(narrow);
        let photo_countdown = !video && a.countdown.is_some();
        let photo_busy = !video && (a.processing || a.countdown.is_some());
        let photo_loading = !video && a.photo_loading(std::time::Instant::now());
        let scope_ready = ready || (!video && a.processing);
        let mut cmd = self.idle_scope(a, x, photo_countdown, scope_ready);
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
            if mic_alpha > 0.01
                && self.tool(
                    "mic",
                    self.layout.mic_x(),
                    Icon::Mic,
                    a.prefs.lang.text().audio,
                    a.panel == Panel::Audio,
                    true,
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
        let more_alpha = if narrow && !a.folded {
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
        let ready = a.can_start();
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
        let lit_target = if a.selecting && !a.processing { 1. } else { 0. };
        let lit = motion::tween_to(
            self.ui.ctx(),
            Id::new("nav.tab.lit"),
            lit_target,
            lit_target,
            instant || a.processing,
        );
        let expand = layout.expand;
        let step = 36. + 50. * expand;
        let center = 25. + 29. * expand;
        let size = 32. + 52. * expand;
        let pill_x = center + tab_pos * step;
        if lit > 0.001 {
            self.ui.painter().rect_filled(
                self.slot(pill_x, size).expand2(vec2(0., expand)),
                17,
                p.tab_active.gamma_multiply(lit),
            );
        }
        for (i, mode, icon, tip, key) in [
            (0., Mode::Photo, Icon::Camera, t.photo, "photo"),
            (1., Mode::Video, Icon::Video, t.video, "video"),
        ] {
            let x = center + i * step;
            let weight = if i == 0. { 1. - tab_pos } else { tab_pos };
            let c = p.text.lerp_to_gamma(p.blue, (lit * weight).clamp(0., 1.));
            let enabled = !a.starting() && a.countdown.is_none();
            let tab_slot = self.slot(x, size);
            let hit = self.button_visual(
                key,
                tab_slot,
                tab_slot,
                if i == 0. { t.drag } else { t.drag_video },
                enabled,
                false,
                Color32::TRANSPARENT,
                Color32::TRANSPARENT,
                14,
                1.,
            );
            if hit.clicked {
                a.switch_mode(mode);
                a.folded = false;
                a.selecting = true;
            }
            #[cfg(debug_assertions)]
            trace::tool(
                icon,
                a.selecting && mode == mode_at_start,
                enabled && self.interactive(tab_slot, 1., true),
            );
            let tab_hovered = hit.hovered;
            let instant_icons = self.static_icons || self.moving || self.reduce;
            icon.paint_motion(
                self.ui,
                Id::new(("nav.mode.icon", key)),
                self.at(x - 23. * expand),
                c,
                20.,
                tab_hovered,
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
                    tip,
                    theme::strong(14.),
                    c.gamma_multiply(label_t),
                );
            }
        }
        (a.mode == Mode::Video, a.can_start())
    }

    fn selection_strip(&mut self, a: &mut State) -> Option<Command> {
        let t = a.prefs.lang.text();
        let regions = if a.prefs.video.multi_source {
            a.sources.len().max(1)
        } else {
            1
        };
        let n = options::file_count(
            a.prefs.export.draft.enabled_count(),
            regions,
            a.prefs.sources,
        );
        let files = format!("{n} {}", t.files);
        let scope = t.flow_short.to_string();
        let mut cmd = None;
        for (id, x, w, label) in [
            ("scope", 54., 92., scope.as_str()),
            ("outputs", 155., 92., files.as_str()),
            ("record", 331., 96., t.flow_record),
            ("cancel", 418., 68., t.cancel),
        ] {
            let r = self.slot(x, w);
            let fill = if id == "record" {
                self.p.blue
            } else {
                Color32::TRANSPARENT
            };
            let hit = self.button_visual(id, r, r, label, true, false, fill, fill, 16, 1.);
            let icon = match id {
                "scope" => Some(Icon::Maximize),
                "outputs" => Some(Icon::Folder),
                "record" => Some(Icon::Video),
                _ => None,
            };
            if let Some(icon) = icon {
                icon.paint_motion(
                    self.ui,
                    Id::new(("selected", id)),
                    self.at(x - 26.),
                    if id == "record" {
                        self.p.on_accent
                    } else {
                        hit.fg
                    },
                    16.,
                    hit.hovered,
                    hit.clicked,
                    0.,
                    self.reduce,
                );
            }
            self.text(
                x + if icon.is_some() { 10. } else { 0. },
                label,
                14.,
                if id == "record" {
                    self.p.on_accent
                } else {
                    hit.fg
                },
            );
            if hit.clicked {
                match id {
                    "scope" => a.panel(Panel::Scope),
                    "outputs" => {
                        a.panel(Panel::Settings);
                        a.group = 2;
                    }
                    "record" => cmd = Some(Command::Start),
                    _ => {
                        a.session_mic = None;
                        a.session_system = None;
                        a.clear_selection(false);
                        a.selecting = false;
                        a.panel = Panel::None;
                    }
                }
            }
        }
        let mic = a.session_mic.unwrap_or(a.prefs.video.mic);
        if self.tool("session-mic", 241., Icon::Mic, t.microphone, mic, true, 1.) {
            a.session_mic = Some(!mic);
        }
        self.fold(a);
        cmd
    }

    fn idle_scope(
        &mut self,
        a: &mut State,
        x: f32,
        photo_countdown: bool,
        ready: bool,
    ) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        let alpha = if photo_countdown {
            0.
        } else {
            self.layout.alpha(x + 56.)
        };
        if alpha > 0.01 {
            self.line(x, alpha);
            let kind = match a.scope_kind {
                ScopeKind::Window => Icon::Window,
                ScopeKind::Screen | ScopeKind::Monitor => Icon::Monitor,
                _ => Icon::Maximize,
            };
            let labelled =
                !ready && !a.narrow && !a.folded && !a.starting() && a.countdown.is_none();
            let scope = if labelled {
                self.slot(x + 47., 86.)
            } else {
                self.slot(x + 32., 48.)
            };
            let selected = a.panel == Panel::Scope
                || a.dragging
                || matches!(
                    a.scope_kind,
                    ScopeKind::Window | ScopeKind::Monitor | ScopeKind::Screen
                );
            let enabled = !a.starting() && a.countdown.is_none();
            let hit = self.button_visual(
                "scope",
                scope,
                self.slot(x + 25., 32.),
                t.scope_region,
                enabled,
                selected,
                p.well,
                Color32::TRANSPARENT,
                14,
                alpha,
            );
            if hit.clicked {
                a.panel(Panel::Scope);
            }
            let instant_icons = self.static_icons || self.moving || self.reduce;
            kind.paint_motion(
                self.ui,
                Id::new("nav.scope.icon"),
                self.at(x + 25.),
                if selected { p.blue } else { p.text }.gamma_multiply(alpha),
                20.,
                hit.hovered,
                hit.clicked,
                0.,
                instant_icons,
            );
            if labelled {
                self.text_a(x + 51., t.flow_short, 13., p.text, alpha);
            }
            Icon::ChevronDown.paint_motion(
                self.ui,
                Id::new("nav.scope.chevron"),
                self.at(x + if labelled { 81. } else { 46. }),
                p.text.gamma_multiply(alpha),
                14.,
                hit.hovered,
                false,
                0.,
                instant_icons,
            );
        }
        let reset_alpha = if photo_countdown
            || (!ready && !a.narrow && !a.folded && !a.starting() && a.countdown.is_none())
        {
            0.
        } else {
            self.layout.alpha(x + 89.)
        };
        if reset_alpha > 0.01
            && self.tool(
                "reset",
                x + 73.,
                Icon::Reset,
                t.reset,
                false,
                ready,
                reset_alpha,
            )
        {
            cmd = Some(Command::Reset);
        }
        cmd
    }
}

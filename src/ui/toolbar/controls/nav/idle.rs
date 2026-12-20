use super::super::super::*;
use super::{record_tip, Nav};

struct ActionFlags {
    ready: bool,
    photo_busy: bool,
    photo_loading: bool,
    video: bool,
}

impl Nav<'_> {
    fn idle_metrics(&self, narrow: bool) -> (f32, f32) {
        let w = self.r.width()
            - if narrow {
                (self.r.width() - 124.).clamp(0., CLOSE_SLOT)
            } else {
                0.
            };
        let expand = if narrow {
            0.
        } else {
            ((w - 124.) / (406. - 124.)).clamp(0., 1.)
        };
        (w, expand)
    }

    fn countdown_beat(&self, n: u64, a: &State) -> f32 {
        let key = Id::new("countdown-beat");
        let now = self.ui.input(|i| i.time);
        let beat = self.ui.data_mut(|d| {
            let item = d.get_temp_mut_or_insert_with(key, || (n, now));
            if item.0 != n {
                *item = (n, now);
            }
            item.1
        });
        let t = if !a.prefs.reduced_motion() && a.prefs.effects.count {
            ((now - beat) / 0.22).clamp(0., 1.) as f32
        } else {
            1.
        };
        if t < 1. {
            crate::ui::repaint::now(self.ui.ctx());
        }
        t
    }
    pub(crate) fn idle(&mut self, a: &mut State) -> Option<Command> {
        let (video, ready, w) = self.idle_tabs(a);
        let narrow = a.narrow;
        let x = if narrow { 88. } else { 192. };
        let photo_countdown = !video && a.countdown.is_some();
        let photo_busy = !video && (a.processing || a.countdown.is_some());
        let photo_loading = !video && a.photo_loading(std::time::Instant::now());
        let scope_ready = ready || (!video && a.processing);
        let mut cmd = self.idle_scope(a, x, photo_countdown, scope_ready);
        let base = if narrow { 228. } else { 406. };
        let extra = (w - base).round().clamp(0., 132.);
        cmd = self
            .idle_video_button(a, x, ready, video, extra, narrow)
            .or(cmd);
        cmd = self
            .idle_action_button(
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
        let shift = (w - base).clamp(-8., 132.);
        if video
            && !narrow
            && extra >= 96.
            && self.reveal(390.)
            && self.tool(
                374.,
                Icon::Mic,
                a.prefs.lang.text().audio,
                a.panel == Panel::Audio,
                true,
            )
        {
            a.panel(Panel::Audio);
        }
        if !narrow && self.reveal(350. + shift) {
            self.line(288. + shift);
            self.utilities(a, 312. + shift);
        }
        self.ui.set_opacity(self.opacity);
        if narrow
            && !a.folded
            && w >= 224.
            && self.tool(
                w - 24.,
                Icon::More,
                a.prefs.lang.text().more,
                a.panel == Panel::More,
                true,
            )
        {
            a.panel(Panel::More);
        }
        self.fold(a);
        cmd
    }

    fn idle_tabs(&mut self, a: &mut State) -> (bool, bool, f32) {
        let t = a.prefs.lang.text();
        let p = self.p;
        let (w, expand) = self.idle_metrics(a.narrow);
        let mode_at_start = a.mode;
        let ready = a.can_start();
        let video = mode_at_start == Mode::Video;
        let tab = if video { 1. } else { 0. };
        let lit = slide(
            self.ui,
            Id::new("mode.tab.lit"),
            a.selecting,
            self.reduce || self.moving,
        );
        let step = 36. + 50. * expand;
        let center = 25. + 29. * expand;
        let size = 32. + 52. * expand;
        if lit > 0. {
            self.ui.painter().rect_filled(
                self.slot(center + tab * step, size)
                    .expand2(vec2(0., expand)),
                17,
                p.tab_active.gamma_multiply(lit),
            );
        }
        for (i, mode, icon, tip) in [
            (0., Mode::Photo, Icon::Camera, t.photo),
            (1., Mode::Video, Icon::Video, t.video),
        ] {
            let x = center + i * step;
            let c = if mode == mode_at_start {
                p.text.lerp_to_gamma(p.blue, lit)
            } else {
                p.text
            };
            if !a.starting()
                && a.countdown.is_none()
                && self.button(
                    if i == 0. { "photo" } else { "video" },
                    self.slot(x, size),
                    if i == 0. { t.drag } else { t.drag_video },
                )
            {
                a.switch_mode(mode);
                a.folded = false;
                a.selecting = true;
            }
            #[cfg(debug_assertions)]
            trace::tool(
                icon,
                a.selecting && mode == mode_at_start,
                !a.starting() && a.countdown.is_none() && self.interactive(self.slot(x, size)),
            );
            icon.paint(self.ui, self.at(x - 23. * expand), c, 20.);
            if expand > 0.65 {
                self.text(
                    x + 11. * expand,
                    tip,
                    14.,
                    c.gamma_multiply((expand - 0.65) / 0.35),
                );
            }
        }
        (video, ready, w)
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
        if !photo_countdown && self.reveal(x + 56.) {
            self.line(x);
            let kind = match a.scope_kind {
                ScopeKind::Window => Icon::Window,
                ScopeKind::Screen | ScopeKind::Monitor => Icon::Monitor,
                _ => Icon::Maximize,
            };
            let scope = self.slot(x + 32., 48.);
            let selected = a.selecting
                || a.panel == Panel::Scope
                || a.dragging
                || matches!(
                    a.scope_kind,
                    ScopeKind::Window | ScopeKind::Monitor | ScopeKind::Screen
                );
            if selected {
                self.ui
                    .painter()
                    .rect_filled(self.slot(x + 25., 32.), 12, p.tab_active);
            }
            if !a.starting() && a.countdown.is_none() && self.button("scope", scope, t.scope_region)
            {
                a.panel(Panel::Scope);
            }
            kind.paint(
                self.ui,
                self.at(x + 25.),
                if selected { p.blue } else { p.text },
                20.,
            );
            Icon::ChevronDown.paint(self.ui, self.at(x + 46.), p.text, 14.);
        }
        if !photo_countdown
            && self.reveal(x + 89.)
            && self.tool(x + 73., Icon::Reset, t.reset, false, ready)
        {
            cmd = Some(Command::Reset);
        }
        cmd
    }

    fn idle_video_button(
        &mut self,
        a: &mut State,
        x: f32,
        ready: bool,
        video: bool,
        extra: f32,
        narrow: bool,
    ) -> Option<Command> {
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        if video && extra > 12. && extra < 96. {
            let size = extra - 10.;
            let rect = self.slot(x + 96. + size / 2., size).expand2(vec2(0., 2.));
            self.ui
                .set_opacity(self.opacity * ((extra - 12.) / 36.).min(1.));
            let fill = if a.starting() || a.countdown.is_some() {
                p.tab_active
            } else if ready {
                self.red()
            } else {
                p.well
            };
            self.ui.painter().rect_filled(rect, 18, fill);
            if narrow && size >= 32. {
                if let Some(n) = a.countdown {
                    self.countdown_beat(n, a);
                    self.text(x + 96. + size / 2., &format!("{n} ×"), 13., p.blue);
                    if self.button("cancel", rect, a.prefs.lang.text().cancel) {
                        cmd = Some(Command::Cancel);
                    }
                } else if a.starting() {
                    self.spinner(x + 96. + size / 2.);
                } else if ready && self.button("start", rect, &record_tip(a, t)) {
                    cmd = Some(Command::Start);
                }
            }
            if size > 26. && !a.starting() && a.countdown.is_none() {
                let c = if !ready { p.muted } else { p.on_danger };
                let fade = ((size - 60.) / 26.).clamp(0., 1.);
                self.ui
                    .painter()
                    .circle_filled(self.at(x + 96. + (size / 2.).min(20.)), 6., c);
                if fade > 0. {
                    self.text(x + 96. + size - 32., t.start, 14., c.gamma_multiply(fade));
                }
            }
        }
        cmd
    }

    fn idle_action_button(
        &mut self,
        a: &mut State,
        x: f32,
        flags: ActionFlags,
        extra: f32,
    ) -> Option<Command> {
        let ActionFlags {
            ready,
            photo_busy,
            photo_loading,
            video,
        } = flags;
        let t = a.prefs.lang.text();
        let p = self.p;
        let mut cmd = None;
        if photo_busy || (video && extra >= 96.) {
            let cx = x + if video { 127. } else { 49. };
            if self.reveal(cx + 43.) {
                let action = self
                    .slot(cx, if video { 74. } else { 86. })
                    .expand2(vec2(0., 2.));
                let busy = photo_loading || a.starting() || a.countdown.is_some();
                // During the short grace window after a capture (`processing`
                // is set but the spinner is deliberately delayed), keep the
                // button in the busy tone. Lighting it red here makes the nav
                // flash back to the ready-to-capture state right after a shot.
                let settling = photo_busy && !photo_loading && a.countdown.is_none();
                let bg = if busy || settling {
                    p.tab_active
                } else if ready {
                    self.red()
                } else {
                    p.well
                };
                self.ui.painter().rect_filled(action, 18, bg);
                if let Some(n) = a.countdown {
                    let t = self.countdown_beat(n, a);
                    self.text(
                        cx - 10.,
                        &format!("{:02}:{:02}", n / 60, n % 60),
                        14. + 2. * (1. - t),
                        p.blue.gamma_multiply(0.75 + 0.25 * t),
                    );
                    Icon::Close.paint(self.ui, self.at(cx + 26.), p.blue, 16.);
                    if self.button("cancel", action, a.prefs.lang.text().cancel) {
                        cmd = Some(Command::Cancel);
                    }
                } else if busy {
                    self.spinner(cx);
                } else {
                    let c = if !ready || settling {
                        p.muted
                    } else {
                        p.on_danger
                    };
                    let clicked = self.button("start", action, &record_tip(a, t));
                    if ready && clicked {
                        cmd = Some(Command::Start);
                    }
                    self.ui.painter().circle_filled(self.at(cx - 23.), 6., c);
                    self.text(cx + 11., t.start, 14., c);
                }
            }
        }
        cmd
    }
}

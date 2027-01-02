use eframe::egui::{Color32, Context, Id, Ui};

pub(crate) const FAST: f32 = 0.12;
pub(crate) const BASE: f32 = 0.22;
pub(crate) const PANEL_SLIDE_PX: f32 = 4.;
pub(crate) const PULSE_PERIOD: f32 = 2.0;
pub(crate) const SPINNER_FPS: f32 = 30.;

pub(crate) fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

pub(crate) fn slide(ui: &Ui, id: Id, active: bool, instant: bool) -> f32 {
    if instant {
        if active {
            1.
        } else {
            0.
        }
    } else {
        ui.ctx().animate_bool_with_time_and_easing(
            id,
            active,
            FAST,
            eframe::egui::emath::easing::cubic_out,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NavTween {
    from: f32,
    to: f32,
    start: f64,
    duration: f64,
    slope: f32,
}

impl NavTween {
    pub(crate) fn settled(value: f32, now: f64) -> Self {
        Self {
            from: value,
            to: value,
            start: now,
            duration: 0.,
            slope: 0.,
        }
    }
    pub(crate) fn retarget(from: f32, to: f32, now: f64, velocity: f32) -> Self {
        let delta = to - from;
        if delta.abs() <= 0.001 {
            return Self::settled(to, now);
        }
        let duration = BASE as f64;
        let limit = 3. * delta / duration as f32;
        let slope = if velocity.abs() < 0.01 {
            limit
        } else if delta > 0. {
            velocity.clamp(0., limit)
        } else {
            velocity.clamp(limit, 0.)
        };
        Self {
            from,
            to,
            start: now,
            duration,
            slope,
        }
    }
    fn t(&self, now: f64) -> f32 {
        if self.duration <= 0. {
            1.
        } else {
            ((now - self.start) / self.duration).clamp(0., 1.) as f32
        }
    }
    pub(crate) fn sample(&self, now: f64) -> f32 {
        let t = self.t(now);
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2. * t3 - 3. * t2 + 1.;
        let h10 = t3 - 2. * t2 + t;
        let h01 = -2. * t3 + 3. * t2;
        self.from * h00 + self.slope * self.duration as f32 * h10 + self.to * h01
    }
    pub(crate) fn velocity(&self, now: f64) -> f32 {
        if self.duration <= 0. || self.t(now) >= 1. {
            return 0.;
        }
        let t = self.t(now);
        let t2 = t * t;
        let dh00 = 6. * t2 - 6. * t;
        let dh10 = 3. * t2 - 4. * t + 1.;
        let dh01 = -6. * t2 + 6. * t;
        let scale = 1. / self.duration as f32;
        (self.from * dh00 + self.slope * self.duration as f32 * dh10 + self.to * dh01) * scale
    }
    pub(crate) fn is_settled(&self, now: f64) -> bool {
        self.duration <= 0. || now - self.start >= self.duration
    }
}

pub(crate) fn tween_to(ctx: &Context, id: Id, target: f32, rest: f32, instant: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let mut tween = ctx.data(|d| d.get_temp::<NavTween>(id));
    if instant {
        tween = Some(NavTween::settled(target, now));
    } else {
        let current = tween.unwrap_or_else(|| {
            if (target - rest).abs() <= 0.001 {
                NavTween::settled(target, now)
            } else {
                NavTween::retarget(rest, target, now, 0.)
            }
        });
        let value = current.sample(now);
        tween = Some(if (target - current.to).abs() > 0.001 {
            let velocity = current.velocity(now);
            NavTween::retarget(value, target, now, velocity)
        } else {
            current
        });
    }
    let t = tween.unwrap();
    ctx.data_mut(|d| d.insert_temp(id, t));
    let value = t.sample(now);
    if !t.is_settled(now) {
        crate::ui::repaint::now(ctx);
    }
    value
}

fn generation(ctx: &Context) -> u64 {
    ctx.data(|d| d.get_temp::<u64>(Id::new("nav.motion.gen")).unwrap_or(0))
}

pub(crate) fn bump_generation(ctx: &Context) {
    let next = generation(ctx).wrapping_add(1);
    ctx.data_mut(|d| d.insert_temp(Id::new("nav.motion.gen"), next));
}

#[derive(Clone, Copy)]
struct ColorTween {
    gen: u64,
    from: Color32,
    to: Color32,
    start: f64,
}

fn sample_color(c: &ColorTween, now: f64) -> Color32 {
    let t = ((now - c.start) / FAST as f64).clamp(0., 1.) as f32;
    c.from.lerp_to_gamma(c.to, ease_out(t))
}

pub(crate) fn color(ctx: &Context, id: Id, target: Color32, instant: bool) -> Color32 {
    let now = ctx.input(|i| i.time);
    let (state, needs_repaint) = ctx.data_mut(|d| {
        let gen = d.get_temp::<u64>(Id::new("nav.motion.gen")).unwrap_or(0);
        let existing = d.get_temp::<ColorTween>(id).filter(|c| c.gen == gen);
        let state = if instant {
            ColorTween {
                gen,
                from: target,
                to: target,
                start: now,
            }
        } else if let Some(c) = existing {
            if c.to != target {
                let current = sample_color(&c, now);
                ColorTween {
                    gen,
                    from: if current == target { target } else { current },
                    to: target,
                    start: now,
                }
            } else {
                c
            }
        } else {
            ColorTween {
                gen,
                from: target,
                to: target,
                start: now,
            }
        };
        let repaint = state.from != state.to && ((now - state.start) as f32) < FAST;
        d.insert_temp(id, state);
        (state, repaint)
    });
    if needs_repaint {
        crate::ui::repaint::now(ctx);
    }
    sample_color(&state, now)
}

#[derive(Clone, Copy)]
struct EnterTween {
    gen: u64,
    key: u64,
    start: f64,
}

pub(crate) fn enter(ctx: &Context, id: Id, key: u64, instant: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let gen = generation(ctx);
    let existing = ctx
        .data(|d| d.get_temp::<EnterTween>(id))
        .filter(|e| e.gen == gen);
    let fresh = existing.is_none();
    let state = if instant {
        EnterTween {
            gen,
            key,
            start: now,
        }
    } else if let Some(e) = existing {
        if e.key != key {
            EnterTween {
                gen,
                key,
                start: now,
            }
        } else {
            e
        }
    } else {
        // Cache mới: nội dung đã hiển thị sẵn, lưu start lùi FAST để frame
        // kế tiếp vẫn tính tiến độ 1 thay vì tụt về 0 rồi leo lại (chớp).
        EnterTween {
            gen,
            key,
            start: now - FAST as f64,
        }
    };
    ctx.data_mut(|d| d.insert_temp(id, state));
    if fresh || instant {
        return 1.;
    }
    let t = ((now - state.start) / FAST as f64).clamp(0., 1.) as f32;
    if t < 1. {
        crate::ui::repaint::now(ctx);
    }
    ease_out(t)
}

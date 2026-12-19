use eframe::egui::{Context, Id};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demand {
    now: bool,
    due: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Now,
    Until(Duration),
}

impl Demand {
    pub fn now(&mut self) {
        self.now = true;
    }
    pub fn after(&mut self, delay: Duration) {
        let due = Instant::now() + delay;
        self.due = Some(self.due.map_or(due, |current| current.min(due)));
    }
    pub fn resolve(&self, now: Instant, enabled: bool) -> Option<Wait> {
        if !enabled {
            return None;
        }
        if self.now {
            return Some(Wait::Now);
        }
        let due = self.due?;
        Some(Wait::Until(due.saturating_duration_since(now)))
    }
}

pub fn next_tick_delay(now: f64, fps: f32) -> Duration {
    let fps = fps.max(1.) as f64;
    let period = 1. / fps;
    let next = ((now / period).floor() + 1.) * period;
    Duration::from_secs_f64((next - now).max(0.))
}

fn key() -> Id {
    Id::new("repaint.demand")
}

pub fn begin(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(key(), Demand::default()));
}

fn with<R>(ctx: &Context, f: impl FnOnce(&mut Demand) -> R) -> R {
    ctx.data_mut(|d| {
        let mut demand = d.get_temp::<Demand>(key()).unwrap_or_default();
        let result = f(&mut demand);
        d.insert_temp(key(), demand);
        result
    })
}

pub fn now(ctx: &Context) {
    with(ctx, |d| d.now());
}

pub fn after(ctx: &Context, delay: Duration) {
    with(ctx, |d| d.after(delay));
}

pub fn rate(ctx: &Context, fps: f32) {
    let now = ctx.input(|i| i.time);
    after(ctx, next_tick_delay(now, fps));
}

pub fn clear(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<Demand>(key()));
}

pub fn flush(ctx: &Context, enabled: bool) -> Option<Wait> {
    let demand = ctx.data_mut(|d| {
        let value = d.get_temp::<Demand>(key()).unwrap_or_default();
        d.remove::<Demand>(key());
        value
    });
    let wait = demand.resolve(Instant::now(), enabled)?;
    match wait {
        Wait::Now => ctx.request_repaint(),
        Wait::Until(delay) => ctx.request_repaint_after(delay),
    }
    Some(wait)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demand_resolves_immediate_over_timer_and_disabled_is_none() {
        let start = Instant::now();
        let mut d = Demand::default();
        assert_eq!(d.resolve(start, true), None);
        d.after(Duration::from_millis(90));
        d.after(Duration::from_millis(16));
        match d.resolve(Instant::now(), true) {
            Some(Wait::Until(wait)) => assert!(wait <= Duration::from_millis(16)),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(d.resolve(start, false), None);
        d.now();
        assert_eq!(d.resolve(start, true), Some(Wait::Now));
    }

    #[test]
    fn tick_delay_aligns_to_frame_grid() {
        let a = next_tick_delay(0.0, 30.0);
        assert!((a.as_secs_f64() - 1. / 30.).abs() < 1e-6);
        let b = next_tick_delay(0.01, 30.0);
        assert!((b.as_secs_f64() - (1. / 30. - 0.01)).abs() < 1e-6);
        let c = next_tick_delay(1. / 30. - 0.001, 30.0);
        assert!(c.as_secs_f64() > 0.0009 && c.as_secs_f64() <= 0.0011);
    }

    #[test]
    fn flush_disabled_discards_demand_without_panicking() {
        let ctx = Context::default();
        begin(&ctx);
        now(&ctx);
        assert_eq!(flush(&ctx, false), None);
        assert_eq!(ctx.data(|d| d.get_temp::<Demand>(key())), None);
    }
}

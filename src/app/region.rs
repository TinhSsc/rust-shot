#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Region {
    pub fn between(a: (i32, i32), b: (i32, i32)) -> Option<Self> {
        let (w, h) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
        (w >= 2 && h >= 2).then_some(Self {
            x: a.0.min(b.0),
            y: a.1.min(b.1),
            w,
            h,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_in_physical_pixels() {
        assert_eq!(
            Region::between((165, 90), (15, 30)),
            Some(Region {
                x: 15,
                y: 30,
                w: 150,
                h: 60
            })
        );
        assert_eq!(Region::between((0, 0), (0, 0)), None);
    }
}

impl Region {
    pub fn intersection(self, r: Self) -> Option<Self> {
        let x = self.x.max(r.x);
        let y = self.y.max(r.y);
        let w = self
            .x
            .saturating_add(self.w)
            .min(r.x + r.w)
            .saturating_sub(x);
        let h = self
            .y
            .saturating_add(self.h)
            .min(r.y + r.h)
            .saturating_sub(y);
        (w >= 2 && h >= 2).then_some(Self { x, y, w, h })
    }
    pub fn edit(
        self,
        (x, y): (i32, i32),
        (u, v): (i32, i32),
        b: Self,
        margin: i32,
    ) -> Option<Self> {
        if self.intersection(b) != Some(self) {
            return Self::between((x, y), (u, v));
        }
        let right = self.x + self.w;
        let bottom = self.y + self.h;
        if x < self.x - margin || x > right + margin || y < self.y - margin || y > bottom + margin {
            return Self::between((x, y), (u, v));
        }
        let mut a = (self.x, self.y);
        let mut z = (right, bottom);
        if (x - self.x).abs() <= margin {
            a.0 = u
        } else if (x - right).abs() <= margin {
            z.0 = u
        }
        if (y - self.y).abs() <= margin {
            a.1 = v
        } else if (y - bottom).abs() <= margin {
            z.1 = v
        }
        if (x - self.x)
            .abs()
            .min((x - right).abs())
            .min((y - self.y).abs())
            .min((y - bottom).abs())
            > margin
        {
            return Some(Self {
                x: (self.x + u - x).clamp(b.x, b.x + b.w - self.w),
                y: (self.y + v - y).clamp(b.y, b.y + b.h - self.h),
                ..self
            });
        }
        Self::between(a, z)
    }
    /// Keeps the aspect ratio of `self` while `new` is dragged from `start`,
    /// anchoring the opposite corner or edge and clamping inside `bounds`.
    pub fn lock_aspect(self, new: Self, start: (i32, i32), bounds: Self, margin: i32) -> Self {
        if self.w < 2 || self.h < 2 {
            return new;
        }
        let old_r = self.x + self.w;
        let old_b = self.y + self.h;
        let near_left = (start.0 - self.x).abs() <= margin;
        let near_right = (start.0 - old_r).abs() <= margin;
        let near_top = (start.1 - self.y).abs() <= margin;
        let near_bottom = (start.1 - old_b).abs() <= margin;
        let mut w = new.w.max(2);
        let mut h = new.h.max(2);
        let scale_h =
            |w: i32| ((w as i64 * self.h as i64 + self.w as i64 / 2) / self.w as i64).max(2) as i32;
        let scale_w =
            |h: i32| ((h as i64 * self.w as i64 + self.h as i64 / 2) / self.h as i64).max(2) as i32;
        if w as i64 * self.h as i64 > h as i64 * self.w as i64 {
            h = scale_h(w);
        } else {
            w = scale_w(h);
        }
        if w > bounds.w {
            w = bounds.w;
            h = scale_h(w);
        }
        if h > bounds.h {
            h = bounds.h;
            w = scale_w(h);
        }
        let horizontal = near_left || near_right;
        let vertical = near_top || near_bottom;
        let (x, y) = if horizontal && vertical {
            let ax = if near_left { old_r } else { self.x };
            let ay = if near_top { old_b } else { self.y };
            let x = if near_left { ax - w } else { ax };
            let y = if near_top { ay - h } else { ay };
            (x, y)
        } else if horizontal {
            let ax = if near_left { old_r } else { self.x };
            let x = if near_left { ax - w } else { ax };
            let cy = self.y + self.h / 2;
            (x, cy - h / 2)
        } else if vertical {
            let ay = if near_top { old_b } else { self.y };
            let y = if near_top { ay - h } else { ay };
            let cx = self.x + self.w / 2;
            (cx - w / 2, y)
        } else {
            let ax = if start.0 > self.x + self.w / 2 {
                self.x
            } else {
                old_r
            };
            let ay = if start.1 > self.y + self.h / 2 {
                self.y
            } else {
                old_b
            };
            let x = if ax == self.x { ax } else { ax - w };
            let y = if ay == self.y { ay } else { ay - h };
            (x, y)
        };
        let x = x.clamp(bounds.x, bounds.x + bounds.w - w);
        let y = y.clamp(bounds.y, bounds.y + bounds.h - h);
        Self { x, y, w, h }
    }
}

#[test]
fn lock_aspect_keeps_ratio_and_anchor() {
    let b = Region::between((0, 0), (1000, 800)).unwrap();
    let r = Region::between((200, 200), (500, 400)).unwrap();
    let got = r.lock_aspect(
        Region {
            x: 200,
            y: 200,
            w: 320,
            h: 220,
        },
        (500, 400),
        b,
        7,
    );
    assert_eq!((got.x, got.y), (200, 200));
    assert_eq!(got.w * r.h, got.h * r.w);
    let got = r.lock_aspect(
        Region {
            x: 180,
            y: 200,
            w: 320,
            h: 200,
        },
        (200, 300),
        b,
        7,
    );
    assert_eq!(got.x + got.w, 500);
    assert_eq!(got.y + got.h / 2, 300);
    assert!((got.w * r.h - got.h * r.w).abs() <= r.w.max(r.h));
    let got = r.lock_aspect(
        Region {
            x: 200,
            y: 200,
            w: 990,
            h: 790,
        },
        (500, 400),
        b,
        7,
    );
    assert!(got.x >= b.x && got.y >= b.y);
    assert!(got.x + got.w <= b.x + b.w && got.y + got.h <= b.y + b.h);
    assert!((got.w * r.h - got.h * r.w).abs() <= r.w.max(r.h));
}

#[test]
fn edit_negative_monitor() {
    let b = Region::between((-1920, 0), (1920, 1080)).unwrap();
    let r = Region::between((-500, 20), (-200, 230)).unwrap();
    for (x, y) in [
        (-500, 20),
        (-500, 230),
        (-200, 20),
        (-200, 230),
        (-350, 20),
        (-350, 230),
        (-500, 100),
        (-200, 100),
    ] {
        let adjusted = r.edit((x, y), (x - 10, y + 10), b, 6).unwrap();
        assert_ne!(r, adjusted);
        assert_eq!(adjusted.intersection(b), Some(adjusted));
    }
    let moved = r.edit((-360, 80), (-1920, 1080), b, 6).unwrap();
    assert_eq!((moved.x, moved.y, moved.w, moved.h), (-1920, 870, 300, 210));
}
#[test]
fn edit_handles_all_eight_points_and_move() {
    let b = Region::between((0, 0), (1000, 800)).unwrap();
    let r = Region::between((200, 200), (500, 400)).unwrap();
    let m = 7;
    let cases = [
        ((200, 200), (180, 180), (180, 180, 320, 220)),
        ((500, 400), (520, 420), (200, 200, 320, 220)),
        ((500, 200), (520, 180), (200, 180, 320, 220)),
        ((200, 400), (180, 420), (180, 200, 320, 220)),
        ((200, 300), (180, 300), (180, 200, 320, 200)),
        ((500, 300), (520, 300), (200, 200, 320, 200)),
        ((350, 200), (350, 180), (200, 180, 300, 220)),
        ((350, 400), (350, 420), (200, 200, 300, 220)),
        ((350, 300), (370, 320), (220, 220, 300, 200)),
    ];
    for (from, to, want) in cases {
        let got = r.edit(from, to, b, m).unwrap();
        assert_eq!((got.x, got.y, got.w, got.h), want, "from {from:?}");
    }
    let clamped = r.edit((350, 300), (2000, 2000), b, m).unwrap();
    assert_eq!((clamped.x, clamped.y), (700, 600));
}

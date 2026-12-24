//! Engine morph hình học giữa hai icon SVG (không phụ thuộc trạng thái ứng dụng).

mod extract;
mod geometry;
mod render;

#[cfg(test)]
mod icon_morph_tests;

use crate::core::icons::Icon;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) use geometry::{is_convex, span};
pub(crate) use render::{paint, paint_reveal_once, paint_state, paint_turn_once};

pub(crate) const SAMPLES: usize = 64;

#[derive(Clone, Debug)]
pub(crate) struct SubPath {
    pub pts: Vec<(f32, f32)>,
    pub width: f32,
    pub fill: f32,
    pub closed: bool,
    pub round: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Shape {
    pub paths: Vec<SubPath>,
}

thread_local! {
    static SHAPES: RefCell<HashMap<u8, Rc<Shape>>> = RefCell::new(HashMap::new());
    static PLANS: RefCell<HashMap<(u8, u8), Rc<geometry::Plan>>> = RefCell::new(HashMap::new());
}

pub(crate) fn shape(icon: Icon) -> Rc<Shape> {
    let key = icon as u8;
    if let Some(found) = SHAPES.with(|cache| cache.borrow().get(&key).cloned()) {
        return found;
    }
    let made = Rc::new(extract::from_svg(icon.svg()));
    SHAPES.with(|cache| {
        cache.borrow_mut().insert(key, made.clone());
    });
    made
}

/// Lấy hình học tại `t` trong [0, 1] cho cặp bất kỳ; cặp ngược dùng chung plan với `1 - t`
/// nên đảo chiều giữa chừng cho hình học đối xứng chính xác.
pub(crate) fn sample(from: Icon, to: Icon, t: f32) -> Vec<SubPath> {
    let t = t.clamp(0.0, 1.0);
    let (a, b) = (from as u8, to as u8);
    let (lo, hi, swapped) = if a <= b {
        (from, to, false)
    } else {
        (to, from, true)
    };
    let key = (lo as u8, hi as u8);
    let plan = PLANS.with(|cache| {
        if let Some(found) = cache.borrow().get(&key).cloned() {
            return found;
        }
        let made = Rc::new(geometry::Plan::new(&shape(lo), &shape(hi)));
        cache.borrow_mut().insert(key, made.clone());
        made
    });
    let u = if swapped { 1.0 - t } else { t };
    plan.sample(u)
}

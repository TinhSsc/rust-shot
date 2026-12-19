#![allow(dead_code)]
#![allow(clippy::all)]
pub const TIME_EPS: f64 = 1e-6;
pub const VALUE_EPS: f64 = 1e-9;
pub const AMPLITUDE_EPS: f64 = 1e-6;
pub const PROFILE_COUNT: usize = 9;

mod analyze;
mod analyze_checks;
mod deviation;
mod profiles;
mod types;
pub use analyze::*;
#[allow(unused_imports)]
pub use deviation::*;
pub use profiles::*;
pub use types::*;

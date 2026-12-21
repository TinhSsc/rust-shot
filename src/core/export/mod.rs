pub mod catalog;
pub mod compose;
pub mod frame;
pub mod probe;
pub mod validate;

mod draft;
mod env;
mod options;
pub mod plan;
pub mod resolve;
mod set;
#[cfg(test)]
mod tests;
mod types;

pub use draft::*;
#[cfg(test)]
pub(crate) use env::*;
pub use options::*;
pub use plan::{OutputPlan, ResolvedPlan};
pub use set::*;
pub use types::*;

pub const VERSION: u16 = 2;
pub const MAX_OUTPUTS: usize = 3;

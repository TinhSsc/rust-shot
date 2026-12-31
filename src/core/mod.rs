#[cfg(test)]
pub(crate) mod anim_metrics;
#[cfg(test)]
pub(crate) mod anim_report;
pub mod clock;
pub mod export;
pub mod ffmpeg;
pub mod icon_morph;
pub mod icons;
pub mod layout;
pub mod net;
#[cfg(test)]
pub(crate) mod oracle;
pub mod qa;
pub mod session;
pub mod shortcuts;
pub mod source;
pub mod theme;
#[cfg(debug_assertions)]
pub mod trace;
pub mod update;

pub const AUDIO_BACKEND_AVAILABLE: bool = true;

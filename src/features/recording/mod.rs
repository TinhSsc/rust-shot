pub mod audio;
pub mod deferred;
mod desktop;
mod encode;
mod encoder;
mod feed;
mod pump;
pub use desktop::Capturer;
pub fn warm_encoder_probe() {
    encoder::warm_after(std::time::Duration::from_millis(1500));
}
pub mod manifest;
pub mod multi;
#[cfg(test)]
mod perf_tests;
mod recover;
pub use crate::core::clock::{Control, Snapshot};
use crate::{i18n::Text, settings::Settings, Region};
use encode::encode;
pub use encode::CANCELLED;
pub use multi::{BranchState, BranchStatus, OutputResult, SessionOutcome};
pub use recover::recover;
pub(crate) use recover::valid_mp4;
pub use recover::verify_decode;
pub(crate) use recover::verify_video;
pub mod verify;
use std::path::Path;

pub fn record(
    mut r: Region,
    path: &Path,
    control: Control,
    settings: &Settings,
    t: &Text,
    window: Option<u64>,
) -> Result<String, String> {
    r.w &= !1;
    r.h &= !1;
    let mut grabber =
        Capturer::new(r, window, settings.show_cursor).map_err(|_| t.capture_fail.to_owned())?;
    encode(r, path, control, settings, t, |frame| grabber.grab(frame))
}

#[cfg(test)]
mod tests;

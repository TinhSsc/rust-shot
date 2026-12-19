mod clock;
pub mod deferred;
mod desktop;
mod encode;
pub mod manifest;
pub mod multi;
mod recover;
use crate::{i18n::Text, platform::bitmap::Bitmap, settings::Settings, Region};
pub use clock::{Control, Snapshot};
use encode::encode;
#[allow(unused_imports)]
pub use encode::CANCELLED;
#[allow(unused_imports)]
pub use multi::{BranchState, BranchStatus, OutputResult, SessionOutcome};
pub use recover::recover;
pub(crate) use recover::valid_mp4;
pub use recover::verify_decode;
pub(crate) use recover::verify_video;
use std::path::Path;

pub(crate) fn grab(bitmap: &mut Bitmap, r: Region, cursor: bool) -> bool {
    desktop::grab(bitmap, r, cursor)
}

pub fn record(
    mut r: Region,
    path: &Path,
    control: Control,
    settings: &Settings,
    t: &Text,
) -> Result<String, String> {
    r.w &= !1;
    r.h &= !1;
    encode(r, path, control, settings, t, |frame| {
        desktop::grab(frame, r, settings.show_cursor)
    })
}

#[cfg(test)]
mod tests;

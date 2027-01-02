use super::*;
use crate::core::theme::native as n;
use crate::platform::overlay::BorderDraw;

/// Fixed capture-border appearance per recording state: colour and line style
/// are hard defaults resolved once per state — no styling options on top.
pub(super) fn video_border(
    ready: bool,
    paused: bool,
) -> (u32, crate::platform::overlay::BorderDraw) {
    use crate::core::theme::native as n;
    use crate::platform::overlay::BorderDraw::{Dashed, Solid};
    if !ready {
        (n::BORDER_READY, Solid)
    } else if paused {
        (n::BORDER_PAUSED, Dashed)
    } else {
        (n::BORDER_REC, Solid)
    }
}

#[test]
fn video_border_states_have_fixed_distinct_appearance() {
    use crate::core::theme::native as n;
    use crate::platform::overlay::BorderDraw::{Dashed, Solid};
    let (not_ready, ready_style) = video_border(false, false);
    let (rec, rec_style) = video_border(true, false);
    let (paused, paused_style) = video_border(true, true);
    assert_eq!(
        (not_ready, ready_style, rec, rec_style, paused, paused_style),
        (
            n::BORDER_READY,
            Solid,
            n::BORDER_REC,
            Solid,
            n::BORDER_PAUSED,
            Dashed
        )
    );
    assert_ne!(not_ready, rec);
    assert_ne!(rec, paused);
}

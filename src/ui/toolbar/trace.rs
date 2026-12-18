use super::{Rect, State};
use crate::core::trace::with_log;
pub(crate) use crate::core::trace::{button, finish, overlay, tool};

pub(crate) fn begin(a: &State, nav: Rect, panel: Option<Rect>) {
    with_log(|log| {
        log.frame += 1;
        log.current = Some(format!("NAV {nav:?} mode={:?} folded={} panel={:?} panel_rect={panel:?} group={} notices={} recording={} selecting={} dragging={} selection={:?} countdown={:?} processing={}\n  icons(pt):",
            a.mode, a.folded, a.panel, a.group, a.notices.len(), a.recording_row(),
            a.selecting, a.dragging, a.selection, a.countdown, a.processing));
    });
}

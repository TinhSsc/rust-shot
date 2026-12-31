use super::*;
use crate::core::export::resolve;
use crate::features::recording::BranchState;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
type Statuses = Arc<Mutex<Vec<recording::BranchStatus>>>;
pub struct Video {
    pub id: u64,
    pub area: Region,
    pub control: recording::Control,
    pub path: PathBuf,
    pub plan: Option<resolve::ResolvedPlan>,
    pub statuses: Option<Statuses>,
    pub audio: Arc<Mutex<Option<recording::audio::Live>>>,
    pub audio_syncing: Arc<std::sync::atomic::AtomicBool>,
    pub audio_session: String,
}
#[derive(Default)]
pub struct Jobs {
    pub video: Option<Video>,
    pub photos: HashMap<u64, Region>,
    /// Window identity per pending photo job; missing means screen-region capture.
    pub photo_windows: HashMap<u64, u64>,
    /// Window identity waiting with a countdown in `pending`.
    pub pending_window: Option<u64>,
    pub next: u64,
    pub file_ops: usize,
    pub pending: Option<(Mode, Region, Instant, Preferences)>,
}
impl Jobs {
    pub fn status(&self) -> Option<recording::Snapshot> {
        self.video.as_ref().map(|v| {
            let mut s = v.control.snapshot();
            if !v.control.ready() && !s.stopped {
                s.elapsed = Duration::ZERO;
                s.paused = false;
            }
            s
        })
    }
    pub fn stop(&self) {
        if let Some(v) = &self.video {
            v.control.stop();
        }
    }
    pub fn saving_progress(&self) -> Option<(usize, usize)> {
        let statuses = self.video.as_ref()?.statuses.as_ref()?;
        let all = statuses.lock().ok()?;
        Some((
            all.iter().filter(|s| s.state == BranchState::Saved).count(),
            all.len(),
        ))
    }
    pub fn busy(&self) -> bool {
        self.video.is_some() || !self.photos.is_empty() || self.file_ops > 0
    }
}
pub(super) fn hide_when_exclusion_unavailable(excluded: bool, allow_self_capture: bool) -> bool {
    !excluded && !allow_self_capture
}

include!("session.rsinc");

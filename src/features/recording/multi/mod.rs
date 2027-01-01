use std::path::PathBuf;
mod branch;
mod compose;
#[cfg(test)]
mod multi_tests;
mod publish;
mod run;
pub use publish::{publish, valid_container};
pub use run::{run, run_sources, statuses};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchState {
    Preparing,
    Running,
    Paused,
    Finalizing,
    Saved,
    Failed,
}

#[derive(Clone, Debug)]
pub struct BranchStatus {
    pub state: BranchState,
    pub frames: u64,
    pub duplicated: u64,
    pub skipped: u64,
}

#[derive(Clone, Debug)]
pub struct OutputResult {
    pub output_id: String,
    pub path: PathBuf,
    pub state: BranchState,
    pub frames: u64,
    pub duplicated: u64,
    pub skipped: u64,
    pub error: Option<String>,
    pub recoverable: bool,
    /// Metadata warnings found after the output was written.
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SessionOutcome {
    pub session_id: String,
    pub outputs: Vec<OutputResult>,
    pub elapsed_ms: u64,
    pub source: Option<PathBuf>,
    pub interrupted: bool,
}
impl SessionOutcome {
    pub fn saved(&self) -> usize {
        self.outputs
            .iter()
            .filter(|o| o.state == BranchState::Saved)
            .count()
    }
    pub fn all_saved(&self) -> bool {
        self.saved() == self.outputs.len() && !self.outputs.is_empty()
    }
}

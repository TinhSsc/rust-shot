pub mod feedback;
use feedback::Cue;
use shell::{Action, Shell};
mod commands;
mod dialog;
mod events;
mod export_cmd;
mod frame;
mod input;
mod layout;
mod notify;
#[cfg(test)]
mod perf_animation_tests;
#[cfg(test)]
mod perf_tests;
mod prefs;
pub mod region;
mod session;
mod session_done;
pub mod shell;
mod snap;
mod startup;
pub mod storage;
use crate::features::{capture, recording};
use crate::platform::tooltips::Tooltips;
use crate::{
    platform::overlay::Overlay,
    settings::preferences::{self, Preferences},
    ui::toolbar::{self, Command, Panel},
    Region,
};
use eframe::egui;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    #[default]
    Photo,
    Video,
}
pub struct App {
    shell: Shell,
    overlay: Overlay,
    tips: Tooltips,
    bar: toolbar::State,
    hidden: bool,
    tray_hidden: bool,
    jobs: session::Jobs,
    anchor: Option<((i32, i32), Option<Region>)>,
    quitting: bool,
    pos: Option<(i32, i32)>,
    offset: (f32, f32),
    previous: Option<(i32, i32)>,
    last_prefs: Preferences,
    feedback: feedback::Feedback,
    last_status: Option<(bool, bool)>,
    temp_open: bool,
    launch: Option<Mode>,
    pending_save: Option<Preferences>,
    focused: Option<bool>,
    window_visible: bool,
}

#![windows_subsystem = "windows"]
mod app;
mod core;
mod features;
mod i18n;
mod instance;
mod logging;
mod platform;
mod settings;
mod ui;
use app::{region::Region, storage::folder, Mode};
use eframe::egui;
use std::time::Duration;
use ui::toolbar;

fn launched_by_autostart<I: IntoIterator<Item = String>>(args: I) -> bool {
    args.into_iter().any(|a| a == "--autostart")
}
#[test]
fn autostart_launch_is_detected() {
    assert!(launched_by_autostart(["--autostart".to_owned()]));
    assert!(!launched_by_autostart(["--help".to_owned()]));
}

include!("main_main_1.rsinc");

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
fn main() -> eframe::Result {
    velopack::VelopackApp::build()
        .set_auto_apply_on_startup(false)
        .run();
    logging::init();
    let args: Vec<String> = std::env::args().collect();
    let autostart = launched_by_autostart(args.iter().cloned());
    if args.iter().any(|a| a == "--help" || a == "-h") {
        logging::event("EXIT", "help");
        let prefs = settings::preferences::Preferences::load();
        println!("rust-shot · {}", prefs.lang.text().help);
        return Ok(());
    }

    if let Some(pos) = args.iter().position(|a| a == "--ffmpeg-check") {
        let (line, code) = match core::ffmpeg::selftest() {
            Ok(path) => (format!("ffmpeg=ok path={}", path.display()), 0),
            Err(e) => (format!("ffmpeg=missing code={}", e.code()), 1),
        };
        if let Some(out) = args.get(pos + 1) {
            let _ = std::fs::write(out, format!("{line}\n"));
        }
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), "{line}");
        std::process::exit(code);
    }

    let mine = instance::current();
    let qa = core::qa::active();
    if qa {
        logging::event("QA", "isolated");
    } else if let Some((running, hwnd)) = instance::running() {
        if instance::newer(&mine, &running) {
            logging::event(
                "SINGLE_INSTANCE",
                &format!("upgrade pid={} build={}", running.pid, running.build),
            );
            let modern = instance::read().is_some_and(|info| info.pid == running.pid);
            instance::request_upgrade(hwnd);
            let exited = if modern {
                instance::wait_exit(running.pid, Duration::from_secs(60))
            } else {
                let _ = instance::wait_exit(running.pid, Duration::from_secs(2));
                if instance::alive(running.pid) {
                    instance::close_window(hwnd);
                }
                instance::wait_exit(running.pid, Duration::from_secs(60))
            };
            if !exited {
                logging::event("SINGLE_INSTANCE", "upgrade-timeout");
                instance::activate(hwnd);
                return Ok(());
            }
        } else {
            logging::event("SINGLE_INSTANCE", "activate-existing");
            instance::activate(hwnd);
            return Ok(());
        }
    }
    if !instance::acquire() {
        logging::event("SINGLE_INSTANCE", "race-activate");
        if !qa {
            if let Some((_, hwnd)) = instance::running() {
                instance::activate(hwnd);
            } else {
                let prefs = settings::preferences::Preferences::load();
                instance::report_missing_window(prefs.lang.text().instance_not_found);
            }
        }
        return Ok(());
    }
    logging::event("SINGLE_INSTANCE", "first");
    instance::write(&mine);
    let prefs = settings::preferences::Preferences::load();
    let packaged =
        crate::features::update::distribution() != crate::core::update::Distribution::Portable;
    platform::identity::apply_aumid(packaged);

    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([toolbar::INITIAL_WIDTH, toolbar::HEIGHT])
        .with_title("Rust Shot")
        .with_icon(egui::IconData {
            rgba: platform::identity::icon_rgba(32),
            width: 32,
            height: 32,
        })
        .with_app_id(platform::identity::app_user_model_id(packaged).unwrap_or("RustShot"))
        .with_resizable(false)
        .with_decorations(false)
        .with_always_on_top()
        .with_transparent(true)
        .with_taskbar(prefs.icon_visibility.shows_taskbar())
        .with_visible(!autostart);
    let result = eframe::run_native(
        "Rust Shot",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, prefs, autostart)?))),
    );
    core::ffmpeg::shutdown(Duration::from_secs(3));
    instance::clear(std::process::id());
    result
}

fn launched_by_autostart<I: IntoIterator<Item = String>>(args: I) -> bool {
    args.into_iter().any(|a| a == "--autostart")
}
#[test]
fn autostart_launch_is_detected() {
    assert!(launched_by_autostart(["--autostart".to_owned()]));
    assert!(!launched_by_autostart(["--help".to_owned()]));
}

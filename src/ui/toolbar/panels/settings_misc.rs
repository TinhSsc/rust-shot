use super::*;

pub(crate) fn more_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let mut cmd = None;
    ui.spacing_mut().item_spacing.y = 3.;
    if close_row(
        ui,
        crate::i18n::text(vi).more_2,
        crate::i18n::text(vi).close_2,
    ) {
        a.panel = Panel::None;
        return None;
    }
    ui.separator();
    if menu_row(ui, &p, Icon::Settings, t.options, true) {
        a.panel(Panel::Settings);
    }
    if menu_row(ui, &p, Icon::Folder, t.folders, true) {
        a.panel(Panel::FolderMenu);
    }
    let taskbar = a.prefs.nav_dock == crate::settings::preferences::NavDock::Taskbar;
    if menu_row(ui, &p, Icon::Monitor, t.nav_dock_taskbar, taskbar) {
        a.prefs.nav_dock = if taskbar {
            crate::settings::preferences::NavDock::Dock
        } else {
            crate::settings::preferences::NavDock::Taskbar
        };
        a.panel = Panel::None;
    }
    if a.narrow
        && !a.folded
        && a.status.is_none()
        && a.countdown.is_none()
        && menu_row(
            ui,
            &p,
            Icon::ChevronLeft,
            crate::i18n::text(vi).collapse_2,
            false,
        )
    {
        a.collapse_nav();
        a.panel = Panel::None;
    }
    if menu_row(ui, &p, Icon::ChevronDown, t.hide_window, false) {
        cmd = Some(Command::Hide);
    }
    if menu_row(ui, &p, Icon::Close, t.quit, false) {
        cmd = Some(Command::Quit);
    }
    cmd
}

pub(crate) fn audio_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    let t = lang.text();
    ui.spacing_mut().item_spacing.y = 4.;
    if close_row(ui, t.audio_2, t.close_2) {
        a.panel = Panel::None;
        return None;
    }
    if !crate::settings::Settings::audio_available() {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
            Icon::Lock.paint(ui, r.center(), p.muted, 13.);
            ui.label(RichText::new(t.audio_not_supported).size(13.).color(p.text));
        });
        ui.label(
            RichText::new(
                t.microphone_and_system_audio_are_not_captured_in_this_build_saved_choices_are_kept,
            )
            .size(12.)
            .color(p.muted),
        );
        return None;
    }
    if toggle_row(ui, &p, Some(Icon::Mic), t.microphone, a.prefs.video.mic) {
        a.prefs.video.mic = !a.prefs.video.mic;
        a.session_mic = Some(a.prefs.video.mic);
    }
    if a.prefs.video.mic {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.volume).size(12.).color(p.muted));
            ui.add(theme::slider(
                Slider::new(&mut a.prefs.video.mic_volume, 0..=100).suffix("%"),
            ));
        });
    }
    if a.mic_error {
        audio_error_row(ui, &p, t.mic_error, a.mic_error_reason.as_deref());
    }
    ui.separator();
    if toggle_row(ui, &p, None, t.system_audio, a.prefs.video.system_audio) {
        a.prefs.video.system_audio = !a.prefs.video.system_audio;
        a.session_system = Some(a.prefs.video.system_audio);
    }
    if a.prefs.video.system_audio {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.volume).size(12.).color(p.muted));
            ui.add(theme::slider(
                Slider::new(&mut a.prefs.video.system_volume, 0..=100).suffix("%"),
            ));
        });
    }
    if a.system_error {
        audio_error_row(ui, &p, t.system_error, a.system_error_reason.as_deref());
    }
    ui.separator();
    if menu_row(ui, &p, Icon::Sliders, t.audio_settings, true) {
        a.panel = Panel::Settings;
        a.group = 2;
        a.section = false;
        a.settings_jump = Some(SettingsJump {
            section: SettingsSection::None,
            anchor: "video.audio",
        });
    }
    None
}

/// Shows why a live audio source failed right under its toggle so the error
/// icon on NAV has a visible explanation when clicked.
fn audio_error_row(ui: &mut Ui, p: &theme::Palette, title: &str, reason: Option<&str>) {
    let text = match reason.map(str::trim).filter(|r| !r.is_empty()) {
        Some(reason) => format!("{title}: {reason}"),
        None => title.to_owned(),
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
        Icon::Warning.paint(ui, r.center(), p.danger, 13.);
        ui.add(Label::new(RichText::new(&text).size(12.).color(p.danger)).truncate())
            .on_hover_text(&text);
    });
}

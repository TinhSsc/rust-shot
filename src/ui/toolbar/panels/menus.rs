use super::notice::notice_card;
use super::scope::scope_menu;
use super::settings::settings_panel;
use super::settings_misc::{audio_panel, more_panel};
use super::update::update_panel;
use super::*;

pub(crate) fn folder_menu(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    ui.spacing_mut().item_spacing.y = 3.;
    let mut cmd = None;
    if close_row(ui, lang.text().folders_2, lang.text().close_2) {
        a.panel = Panel::None;
        return None;
    }
    ui.separator();
    if menu_row(ui, &p, Icon::Folder, lang.text().photo_folder, false) {
        a.panel = Panel::None;
        cmd = Some(Command::Open(a.prefs.directories[0].clone()));
    }
    if menu_row(ui, &p, Icon::Folder, lang.text().video_folder, false) {
        a.panel = Panel::None;
        cmd = Some(Command::Open(a.prefs.directories[1].clone()));
    }
    if menu_row(ui, &p, Icon::History, lang.text().recent_files, false) {
        a.panel = Panel::Folders;
        a.filter = 0;
        a.section = false;
    }
    if let Some(last) = a.last_saved.as_ref().or_else(|| a.history.first()) {
        if menu_row(ui, &p, Icon::Download, lang.text().just_saved, false) {
            cmd = Some(Command::Reveal(last.clone()));
            a.panel = Panel::None;
        }
    } else {
        ui.horizontal(|ui| {
            ui.add_space(6.);
            ui.label(
                RichText::new(lang.text().no_saved_files_yet)
                    .color(p.muted)
                    .size(13.),
            );
        });
    }
    cmd
}

pub(crate) fn render(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let mut cmd = None;
    if a.confirm_open() {
        return notice_card(ui, a);
    }
    if a.panel == Panel::None {
        if a.notices.is_empty() {
            return None;
        }
        return notice_card(ui, a);
    }
    if a.panel == Panel::Settings {
        if ui.available_height() < 330. && !a.export_large() {
            return ScrollArea::vertical()
                .id_salt("small-settings")
                .show(ui, |ui| {
                    ui.set_min_height(392.);
                    settings_panel(ui, a)
                })
                .inner;
        }
        return settings_panel(ui, a);
    }
    if a.panel == Panel::More {
        return ScrollArea::vertical()
            .id_salt("more")
            .show(ui, |ui| more_panel(ui, a))
            .inner;
    }
    if a.panel == Panel::Audio {
        return ScrollArea::vertical()
            .id_salt("audio")
            .show(ui, |ui| audio_panel(ui, a))
            .inner;
    }
    if a.panel == Panel::Update {
        return ScrollArea::vertical()
            .id_salt("update")
            .show(ui, |ui| update_panel(ui, a))
            .inner;
    }
    if a.panel == Panel::ShortcutSetup {
        return shortcut_setup_panel(ui, a);
    }
    if a.panel == Panel::FolderMenu {
        return ScrollArea::vertical()
            .id_salt("folders")
            .show(ui, |ui| folder_menu(ui, a))
            .inner;
    }
    if a.panel != Panel::Scope {
        if close_row(ui, t.folders, crate::i18n::text(vi).close_2) {
            a.panel = Panel::None;
        }
        ui.separator();
    }
    ScrollArea::vertical()
        .id_salt((a.panel as u8, a.scope_sub.map(|x| x as u8)))
        .show(ui, |ui| match a.panel {
            Panel::Scope => cmd = scope_menu(ui, a).or(cmd.take()),
            Panel::Folders => {
                cmd = super::super::history::show(ui, a);
            }
            _ => {}
        });
    cmd
}

fn shortcut_setup_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    a.sc.bounds = ui.max_rect();
    ui.label(
        RichText::new(t.setup_shortcuts)
            .font(theme::strong(18.))
            .color(p.text),
    );
    ui.label(
        RichText::new(t.setup_shortcuts_hint)
            .size(12.)
            .color(p.muted),
    );
    ui.add_space(4.);
    a.sc.onboarding = true;
    let page = a.shortcuts_page;
    let cmd = page.and_then(|page| page(ui, a));
    if a.sc.onboarding_done {
        a.sc.onboarding_done = false;
        a.sc.onboarding = false;
        a.prefs.shortcuts_tour_done = true;
        a.panel = Panel::None;
    }
    cmd
}

use super::*;

pub(crate) fn settings_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    let mut cmd = None;
    a.sc.bounds = ui.max_rect();
    if close_row(
        ui,
        tr("Cài đặt rust-shot", "rust-shot Settings"),
        tr("Đóng", "Close"),
    ) {
        a.panel = Panel::None;
        a.section = false;
    }
    ui.separator();
    let mut items = options::group_items(a);
    let export = items.len();
    debug_assert_eq!(
        export, EXPORT_GROUP,
        "group index drifted from EXPORT_GROUP"
    );
    items.push((Icon::Download, tr("Xuất video", "Video export").into()));
    let order = || (0..3).chain([export]).chain(3..export);
    let group = a.group.min(export);
    a.group = group;
    let large = a.export_large();
    let compact = ui.available_width() < 510.;
    if compact {
        ComboBox::from_id_salt("settings-section")
            .selected_text(items[group].1.clone())
            .show_ui(ui, |ui| {
                for i in order() {
                    let name = items[i].1.clone();
                    if ui.selectable_label(i == group, name).clicked() {
                        if i == export {
                            enter_export(a);
                        } else {
                            a.group = i;
                        }
                    }
                }
            });
    }
    ui.horizontal_top(|ui| {
        if !compact && !large {
            ScrollArea::vertical()
                .id_salt("settings-sidebar")
                .max_width(148.)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(148.);
                        ui.spacing_mut().item_spacing.y = 2.;
                        for i in order() {
                            let (icon, name) = &items[i];
                            let sel = i == group;
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 26.),
                                Sense::hover(),
                            );
                            let b = interactive_row(ui, &p, r, name, sel);
                            icon.paint(
                                ui,
                                pos2(r.left() + 14., r.center().y),
                                if sel { p.blue } else { p.muted },
                                16.,
                            );
                            if sel {
                                ui.painter().text(
                                    pos2(r.left() + 30., r.center().y),
                                    Align2::LEFT_CENTER,
                                    name.clone(),
                                    theme::strong(13.),
                                    p.blue,
                                );
                            } else {
                                label(
                                    ui,
                                    pos2(r.left() + 30., r.center().y),
                                    Align2::LEFT_CENTER,
                                    name,
                                    13.,
                                    p.muted,
                                );
                            }
                            if b.clicked() {
                                if i == export {
                                    enter_export(a);
                                } else {
                                    a.group = i;
                                }
                            }
                        }
                    });
                });
            ui.separator();
        }
        ui.vertical(|ui| {
            if group == export {
                cmd = a.export_page.and_then(|page| page(ui, a)).or(cmd.take());
            } else {
                let (title, desc) = options::group_header(a, group);
                ui.label(RichText::new(title).font(theme::strong(18.)));
                ui.label(RichText::new(desc).color(p.muted).size(13.));
                ui.add_space(6.);
                ScrollArea::vertical()
                    .id_salt(("settings", group))
                    .show(ui, |ui| {
                        cmd = options::show(ui, a).or(cmd.take());
                    });
            }
        });
    });
    cmd
}

pub(crate) fn enter_export(a: &mut State) {
    a.group = EXPORT_GROUP;
    a.export.view = ExportView::Basic;
    a.export.editor = None;
    a.export.large = false;
}

pub(crate) fn more_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;
    ui.spacing_mut().item_spacing.y = 3.;
    if close_row(ui, tr("Thêm", "More"), tr("Đóng", "Close")) {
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
    if a.narrow
        && !a.folded
        && a.status.is_none()
        && a.countdown.is_none()
        && menu_row(ui, &p, Icon::ChevronLeft, tr("Thu gọn", "Collapse"), false)
    {
        a.folded = true;
        a.panel = Panel::None;
    }
    if menu_row(ui, &p, Icon::ChevronDown, t.hide, false) {
        cmd = Some(Command::Hide);
    }
    if menu_row(ui, &p, Icon::Close, t.quit, false) {
        cmd = Some(Command::Quit);
    }
    cmd
}

pub(crate) fn toggle_row(
    ui: &mut Ui,
    p: &theme::Palette,
    icon: Option<Icon>,
    text: &str,
    on: bool,
) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.), Sense::hover());
    let b = interactive_row(ui, p, r, text, false);
    let cy = r.center().y;
    let text_x = match icon {
        Some(icon) => {
            icon.paint(
                ui,
                pos2(r.left() + 18., cy),
                if b.hovered() { p.blue } else { p.muted },
                theme::MENU_ICON,
            );
            36.
        }
        None => 4.,
    };
    label(
        ui,
        pos2(r.left() + text_x, cy),
        Align2::LEFT_CENTER,
        text,
        14.,
        p.text,
    );
    let track = Rect::from_center_size(pos2(r.right() - 22., cy), vec2(34., 19.));
    let t =
        ui.ctx()
            .animate_bool_with_time(b.id.with(("switch", text)), on, ui.style().animation_time);
    ui.painter()
        .rect_filled(track, 10, if on { p.blue } else { p.muted });
    ui.painter()
        .circle_filled(pos2(track.left() + 9.5 + 15. * t, cy), 7., p.toggle_knob);
    b.clicked()
}

pub(crate) fn audio_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    ui.spacing_mut().item_spacing.y = 4.;
    if close_row(ui, tr("Âm thanh", "Audio"), tr("Đóng", "Close")) {
        a.panel = Panel::None;
        return None;
    }
    if toggle_row(
        ui,
        &p,
        Some(Icon::Mic),
        tr("Micrô", "Microphone"),
        a.prefs.video.mic,
    ) {
        a.prefs.video.mic = !a.prefs.video.mic;
    }
    if toggle_row(
        ui,
        &p,
        Some(Icon::Volume),
        tr("Âm thanh hệ thống", "System audio"),
        a.prefs.video.system_audio,
    ) {
        a.prefs.video.system_audio = !a.prefs.video.system_audio;
    }
    ui.label(
        RichText::new(tr(
            "Chỉ lưu tùy chọn, chưa thu âm.",
            "Preferences only. No audio yet.",
        ))
        .size(12.)
        .color(p.muted),
    );
    None
}

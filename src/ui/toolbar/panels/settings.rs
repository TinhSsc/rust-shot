use super::*;

pub(crate) fn settings_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    let mut cmd = None;
    a.sc.bounds = ui.max_rect();
    let compact = ui.available_width() < 510.;
    let large = a.export_large();
    let show_sidebar = !compact && !large;
    let collapsed = a.prefs.sidebar_collapsed;
    let toggle = show_sidebar.then(|| {
        if collapsed {
            (
                Icon::ChevronRight,
                tr("Mở rộng sidebar", "Expand sidebar"),
            )
        } else {
            (
                Icon::ChevronLeft,
                tr("Thu gọn sidebar", "Collapse sidebar"),
            )
        }
    });
    let (close, toggle_clicked) =
        close_row_action(ui, tr("Cài đặt", "Settings"), tr("Đóng", "Close"), toggle);
    if close {
        a.panel = Panel::None;
        a.section = false;
    }
    if toggle_clicked {
        a.prefs.sidebar_collapsed = !collapsed;
    }
    ui.separator();
    let items = options::group_items(a);
    debug_assert_eq!(items.len(), options::PAGE_COUNT);
    let group = if a.group == EXPORT_GROUP || a.group >= items.len() {
        2
    } else {
        a.group
    };
    let export_mode = a.group == EXPORT_GROUP;
    if compact {
        options::combo("settings-section")
            .selected_text(items[group].1.clone())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (i, (_, item_name)) in items.iter().enumerate() {
                    let name = item_name.clone();
                    if ui.selectable_label(i == group, name).clicked() {
                        a.group = i;
                        a.settings_search.clear();
                        a.settings_search_prev = None;
                        a.settings_jump = None;
                    }
                }
            });
        ui.add_space(4.);
    }
    ui.horizontal_top(|ui| {
        if show_sidebar {
            settings_sidebar(ui, a, &p, &items, group, export_mode);
            ui.separator();
        }
        ui.vertical(|ui| {
            cmd = settings_content(ui, a, &p, group, export_mode).or(cmd.take());
        });
    });
    cmd
}

fn settings_content(
    ui: &mut Ui,
    a: &mut State,
    p: &theme::Palette,
    group: usize,
    export_mode: bool,
) -> Option<Command> {
    let mut cmd = None;
    let searching = settings_search_bar(ui, a, p);
    ui.add_space(4.);
    if searching {
        settings_search_results(ui, a, p);
    } else if export_mode {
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
    cmd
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
    ui.label(
        RichText::new(tr("Âm thanh: Chưa hỗ trợ 🔒", "Audio: Not supported 🔒"))
            .size(13.)
            .color(p.text),
    );
    ui.label(
        RichText::new(tr(
            "Chưa thu được micrô hoặc âm thanh máy tính trong bản này. Lựa chọn đã lưu được giữ nguyên.",
            "Microphone and system audio are not captured in this build. Saved choices are kept.",
        ))
        .size(12.)
        .color(p.muted),
    );
    let _ = (&p, tr("", ""));
    None
}

fn settings_search_bar(ui: &mut Ui, a: &mut State, p: &theme::Palette) -> bool {
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    let mut query = a.settings_search.clone();
    let mut clear = false;
    Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1_f32, p.edge))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let row_w = ui.available_width();
                let icon_w = 16.;
                let spacing = ui.spacing().item_spacing.x;
                let clear_w = if query.is_empty() { 0. } else { 24. };
                let reserved = icon_w
                    + spacing
                    + if query.is_empty() {
                        0.
                    } else {
                        clear_w + spacing
                    };
                let edit_w = (row_w - reserved - 6.).max(60.);
                let (icon_rect, _) = ui.allocate_exact_size(vec2(icon_w, 24.), Sense::hover());
                Icon::Search.paint(ui, icon_rect.center(), p.muted, 14.);
                ui.add_sized(
                    [edit_w, 24.],
                    TextEdit::singleline(&mut query)
                        .frame(false)
                        .hint_text(tr("Tìm cài đặt...", "Search settings..."))
                        .desired_width(edit_w)
                        .margin(Margin::symmetric(0, 2)),
                );
                if !query.is_empty() {
                    let (r, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
                    let b = interactive_row(ui, p, r, tr("Xóa tìm kiếm", "Clear search"), false);
                    Icon::Close.paint(
                        ui,
                        r.center(),
                        if b.hovered() { p.text } else { p.muted },
                        12.,
                    );
                    if b.clicked() {
                        clear = true;
                    }
                }
            });
        });
    if clear {
        query.clear();
    }
    let was_empty = a.settings_search.trim().is_empty();
    let now_empty = query.trim().is_empty();
    if query != a.settings_search {
        if was_empty && !now_empty {
            a.settings_search_prev = Some(a.group);
        } else if !was_empty && now_empty {
            a.settings_jump = None;
            if let Some(prev) = a.settings_search_prev.take() {
                a.group = prev;
            }
        }
        a.settings_search = query;
    }
    !a.settings_search.trim().is_empty()
}

fn settings_search_results(ui: &mut Ui, a: &mut State, p: &theme::Palette) {
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    let hits = options::search_hits(&a.settings_search, lang == Language::Vi);
    ScrollArea::vertical()
        .id_salt("settings-search")
        .show(ui, |ui| {
            if hits.is_empty() {
                ui.add_space(24.);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(tr("Không tìm thấy cài đặt", "No settings found"))
                            .font(theme::strong(15.))
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(tr(
                            "Thử từ khóa khác hoặc xóa tìm kiếm.",
                            "Try another keyword or clear the search.",
                        ))
                        .size(12.)
                        .color(p.muted),
                    );
                    if ui.button(tr("Xóa tìm kiếm", "Clear search")).clicked() {
                        a.settings_search.clear();
                        a.settings_jump = None;
                        if let Some(prev) = a.settings_search_prev.take() {
                            a.group = prev;
                        }
                    }
                });
            } else {
                for hit in hits {
                    let sel = hit.page == a.group;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::hover());
                    let b = interactive_row(ui, p, r, hit.title, sel);
                    label(
                        ui,
                        pos2(r.left() + 12., r.center().y - 8.),
                        Align2::LEFT_CENTER,
                        hit.title,
                        14.,
                        if sel { p.blue } else { p.text },
                    );
                    label(
                        ui,
                        pos2(r.left() + 12., r.center().y + 9.),
                        Align2::LEFT_CENTER,
                        hit.group,
                        11.,
                        p.muted,
                    );
                    Icon::ChevronRight.paint(
                        ui,
                        pos2(r.right() - 14., r.center().y),
                        p.muted,
                        12.,
                    );
                    if b.clicked() {
                        a.group = hit.page;
                        a.settings_jump = Some(SettingsJump {
                            section: hit.section,
                            anchor: hit.anchor,
                        });
                        a.settings_search.clear();
                        a.settings_search_prev = None;
                    }
                }
            }
        });
}

fn settings_sidebar(
    ui: &mut Ui,
    a: &mut State,
    p: &theme::Palette,
    items: &[(Icon, String)],
    group: usize,
    export_mode: bool,
) {
    let collapsed = a.prefs.sidebar_collapsed;
    let side_w = if collapsed { 46. } else { 148. };
    ScrollArea::vertical()
        .id_salt("settings-sidebar")
        .max_width(side_w)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(side_w);
                ui.spacing_mut().item_spacing.y = 2.;
                for (i, (icon, name)) in items.iter().enumerate() {
                    let sel = i == group && !export_mode;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::hover());
                    let b = interactive_row(ui, p, r, name, sel);
                    let icon_x = if collapsed { r.center().x } else { r.left() + 14. };
                    icon.paint(
                        ui,
                        pos2(icon_x, r.center().y),
                        if sel { p.blue } else { p.muted },
                        16.,
                    );
                    if !collapsed {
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
                    }
                    if b.clicked() {
                        a.group = i;
                        a.settings_search.clear();
                        a.settings_search_prev = None;
                        a.settings_jump = None;
                    }
                }
            });
        });
}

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
    let items = options::group_items(a);
    debug_assert_eq!(items.len(), options::PAGE_COUNT);
    let group = if a.group == EXPORT_GROUP || a.group >= items.len() {
        2
    } else {
        a.group
    };
    let export_mode = a.group == EXPORT_GROUP;
    let large = a.export_large();
    let compact = ui.available_width() < 510.;
    if settings_search_ui(ui, a, &p) {
        return cmd;
    }
    if compact {
        ComboBox::from_id_salt("settings-section")
            .selected_text(items[group].1.clone())
            .show_ui(ui, |ui| {
                for (i, (_, item_name)) in items.iter().enumerate() {
                    let name = item_name.clone();
                    if ui.selectable_label(i == group, name).clicked() {
                        a.group = i;
                    }
                }
            });
    }
    ui.horizontal_top(|ui| {
        if !compact && !large {
            settings_sidebar(ui, a, &p, &items, group, export_mode);
            ui.separator();
        }
        ui.vertical(|ui| {
            if export_mode {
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

#[allow(dead_code)]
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

fn settings_search_ui(ui: &mut Ui, a: &mut State, p: &theme::Palette) -> bool {
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };
    let mut query = a.settings_search.clone();
    ui.horizontal(|ui| {
        Icon::Search.paint(
            ui,
            pos2(ui.cursor().left() + 8., ui.cursor().top() + 15.),
            p.muted,
            13.,
        );
        ui.add(
            TextEdit::singleline(&mut query)
                .hint_text(tr("Tìm cài đặt...", "Search settings..."))
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(22, 5)),
        );
    });
    if query != a.settings_search {
        a.settings_search = query;
    }
    if a.settings_search.trim().is_empty() {
        return false;
    }
    let hits = options::search_pages(&a.settings_search, lang == Language::Vi);
    ScrollArea::vertical()
        .id_salt("settings-search")
        .show(ui, |ui| {
            if hits.is_empty() {
                ui.label(
                    RichText::new(tr("Không tìm thấy cài đặt", "No settings found")).color(p.muted),
                );
                if ui.button(tr("Xóa tìm kiếm", "Clear search")).clicked() {
                    a.settings_search.clear();
                }
            } else {
                for (page, name) in hits {
                    let sel = page == a.group;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 28.), Sense::hover());
                    if interactive_row(ui, p, r, name, sel).clicked() {
                        a.group = page;
                        a.settings_search.clear();
                    }
                }
            }
        });
    true
}

fn settings_sidebar(
    ui: &mut Ui,
    a: &mut State,
    p: &theme::Palette,
    items: &[(Icon, String)],
    group: usize,
    export_mode: bool,
) {
    let lang = a.prefs.lang;
    let tr = |v: &'static str, e: &'static str| if lang == Language::Vi { v } else { e };

    let collapsed = a.prefs.sidebar_collapsed;
    let side_w = if collapsed { 46. } else { 148. };
    ScrollArea::vertical()
        .id_salt("settings-sidebar")
        .max_width(side_w)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(side_w);
                ui.spacing_mut().item_spacing.y = 2.;
                let toggle = if collapsed { "▶" } else { "◀" };
                if ui
                    .small_button(toggle)
                    .on_hover_text(tr("Thu gọn/mở sidebar", "Collapse/expand sidebar"))
                    .clicked()
                {
                    a.prefs.sidebar_collapsed = !collapsed;
                }
                for (i, (icon, name)) in items.iter().enumerate() {
                    let sel = i == group && !export_mode;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::hover());
                    let b = interactive_row(ui, p, r, name, sel);
                    icon.paint(
                        ui,
                        pos2(r.left() + 14., r.center().y),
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
                    }
                }
            });
        });
}

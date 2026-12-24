use super::*;

pub(super) fn settings_search_bar(ui: &mut Ui, a: &mut State, p: &theme::Palette) -> bool {
    let lang = a.prefs.lang;
    let was_empty = a.settings_search.trim().is_empty();
    let mut clear = false;
    Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1_f32, p.edge))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let query = &mut a.settings_search;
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
                let bar_rect = ui.max_rect();
                let search_hover = ui
                    .input(|i| i.pointer.hover_pos())
                    .is_some_and(|pt| bar_rect.contains(pt));
                Icon::Search.paint_motion(
                    ui,
                    eframe::egui::Id::new(("settings.search.icon", icon_rect.left().to_bits())),
                    icon_rect.center(),
                    p.muted,
                    14.,
                    search_hover,
                    false,
                    0.,
                    ui.style().animation_time <= 0.,
                );
                ui.add_sized(
                    [edit_w, 24.],
                    TextEdit::singleline(query)
                        .frame(false)
                        .hint_text(lang.text().search_settings)
                        .desired_width(edit_w)
                        .margin(Margin::symmetric(0, 2)),
                );
                if !query.is_empty() {
                    let (r, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
                    let b = interactive_row(ui, p, r, lang.text().clear_search, false);
                    let instant = ui.style().animation_time <= 0.;
                    Icon::Close.paint_motion(
                        ui,
                        b.id,
                        r.center(),
                        if b.hovered() { p.text } else { p.muted },
                        12.,
                        b.hovered(),
                        b.clicked(),
                        0.,
                        instant,
                    );
                    if b.clicked() {
                        clear = true;
                    }
                }
            });
        });
    if clear {
        a.settings_search.clear();
    }
    let now_empty = a.settings_search.trim().is_empty();
    if was_empty && !now_empty {
        a.settings_search_prev = Some(a.group);
    } else if !was_empty && now_empty {
        a.settings_jump = None;
        if let Some(prev) = a.settings_search_prev.take() {
            a.group = prev;
        }
    }
    !a.settings_search.trim().is_empty()
}

pub(super) fn settings_search_results(ui: &mut Ui, a: &mut State, p: &theme::Palette) {
    let lang = a.prefs.lang;
    let hits = options::search_hits_cached(ui, &a.settings_search, lang == Language::Vi);
    ScrollArea::vertical()
        .id_salt("settings-search")
        .show(ui, |ui| {
            if hits.is_empty() {
                ui.add_space(24.);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(lang.text().no_settings_found)
                            .font(theme::strong(15.))
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(lang.text().try_another_keyword_or_clear_the_search)
                            .size(12.)
                            .color(p.muted),
                    );
                    if ui.button(lang.text().clear_search).clicked() {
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
                    let instant = ui.style().animation_time <= 0.;
                    Icon::ChevronRight.paint_motion(
                        ui,
                        b.id.with("chevron"),
                        pos2(r.right() - 14., r.center().y),
                        p.muted,
                        12.,
                        b.hovered(),
                        b.clicked(),
                        0.,
                        instant,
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

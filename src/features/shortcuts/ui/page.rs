use super::*;

pub fn page(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    let vi = a.prefs.lang == Language::Vi;
    a.sc.row_rects.clear();
    page_search(ui, a, &p, vi);
    let ids: Vec<Id> = Id::ALL.into_iter().filter(|id| visible(a, *id)).collect();
    let list_h = (ui.available_height() - 30.).max(80.);
    let clicked = page_list(ui, a, &p, &ids, list_h, vi);
    page_capture_outside(ui, a);
    if let Some((id, cap, clear, reset, toggle)) = clicked {
        page_click(a, id, cap, clear, reset, toggle);
    }
    page_footer(ui, a, &p, vi);
    paint_overlays(ui, a, &p);
    None
}

fn page_search(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    ui.horizontal(|ui| {
        let full = ui.available_width();
        let field_w = (full - 128.).max(150.);
        let (r, _) = ui.allocate_exact_size(vec2(field_w, 29.), Sense::hover());
        let _resp = ui.put(
            r,
            TextEdit::singleline(&mut a.sc.search)
                .hint_text(tr("Tìm phím tắt…", "Search shortcuts…"))
                .margin(Margin::symmetric(26, 5))
                .desired_width(field_w),
        );
        Icon::Search.paint(ui, pos2(r.left() + 9., r.center().y), p.muted, 13.);
        let mut filter = a.sc.filter;
        ComboBox::from_id_salt("sc-filter")
            .selected_text(match filter {
                ScFilter::All => tr("Tất cả", "All"),
                ScFilter::Bound => tr("Đã gán", "Assigned"),
                ScFilter::Unbound => tr("Chưa gán", "Unassigned"),
                ScFilter::Disabled => tr("Đang tắt", "Disabled"),
                ScFilter::Conflict => tr("Xung đột", "Conflicts"),
                ScFilter::Error => tr("Lỗi đăng ký", "Registration errors"),
                ScFilter::Changed => tr("Đã thay đổi", "Changed"),
            })
            .width(120.)
            .show_ui(ui, |ui| {
                for (value, label) in [
                    (ScFilter::All, tr("Tất cả", "All")),
                    (ScFilter::Bound, tr("Đã gán", "Assigned")),
                    (ScFilter::Unbound, tr("Chưa gán", "Unassigned")),
                    (ScFilter::Disabled, tr("Đang tắt", "Disabled")),
                    (ScFilter::Conflict, tr("Xung đột", "Conflicts")),
                    (ScFilter::Error, tr("Lỗi đăng ký", "Registration errors")),
                    (ScFilter::Changed, tr("Đã thay đổi", "Changed")),
                ] {
                    ui.selectable_value(&mut filter, value, label);
                }
            });
        a.sc.filter = filter;
    });
}

fn page_list(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    ids: &[Id],
    list_h: f32,
    vi: bool,
) -> Option<(Id, bool, bool, bool, bool)> {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut clicked: Option<(Id, bool, bool, bool, bool)> = None;
    ScrollArea::vertical()
        .id_salt(("sc-list", a.sc.filter as u8))
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            if ids.is_empty() {
                ui.add_space(18.);
                ui.vertical_centered(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(vec2(22., 24.), Sense::hover());
                    Icon::Search.paint(ui, icon_rect.center(), p.muted, 20.);
                    ui.label(
                        RichText::new(tr("Không có phím tắt phù hợp", "No shortcut matches"))
                            .size(12.5)
                            .color(p.muted),
                    );
                    if ui
                        .button(
                            RichText::new(tr("Xóa tìm kiếm và bộ lọc", "Clear search and filters"))
                                .size(12.)
                                .color(p.blue),
                        )
                        .clicked()
                    {
                        a.sc.search.clear();
                        a.sc.filter = ScFilter::All;
                    }
                });
                return;
            }
            for id in ids {
                let (r, cap, clear, reset, toggle) = row(ui, a, p, *id);
                a.sc.row_rects.push((*id, r));
                if a.sc.reveal == Some(*id) {
                    let motion = if a.prefs.reduce_motion {
                        eframe::egui::style::ScrollAnimation::none()
                    } else {
                        eframe::egui::style::ScrollAnimation::new(1000., Rangef::new(0.2, 0.25))
                    };
                    ui.scroll_to_rect_animation(r, Some(Align::Center), motion);
                    a.sc.popover = None;
                    a.sc.reveal = None;
                }
                if cap || clear || reset || toggle {
                    clicked = Some((*id, cap, clear, reset, toggle));
                }
            }
        });
    clicked
}

fn page_capture_outside(ui: &mut Ui, a: &mut Ctx) {
    if let Some(cap_state) = a.sc.capture.as_ref() {
        let id = cap_state.id;
        let cap_rect =
            a.sc.row_rects
                .iter()
                .find(|(rid, _)| *rid == id)
                .map(|(_, r)| {
                    let cy = r.center().y;
                    Rect::from_min_size(pos2(r.left() + 26., cy - 14.), vec2(r.width(), 28.))
                });
        let outside = ui.input(|i| {
            i.pointer.any_pressed()
                && cap_rect.is_some_and(|rect| {
                    i.pointer
                        .interact_pos()
                        .is_some_and(|pos| !rect.contains(pos))
                })
        });
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        if outside || !focused {
            a.sc.capture = None;
            a.sc.pending_all = false;
        }
    }
}

fn page_click(a: &mut Ctx, id: Id, cap: bool, clear: bool, reset: bool, toggle: bool) {
    if cap {
        start_capture(a, id);
    }
    if clear {
        clear_now(a, id);
    }
    if reset {
        restore_now(a, id);
    }
    if toggle {
        let on = !a.prefs.shortcuts.get(id).enabled;
        let binding = a.prefs.shortcuts.binding(id);
        let other = binding
            .filter(|_| on)
            .and_then(|b| conflict::conflict_with(&a.prefs.shortcuts, id, b));
        if let (true, Some(binding), Some(other)) = (on, binding, other) {
            a.sc.popover = Some(Popover::Conflict {
                id,
                staged: binding,
                other,
                enable: true,
            });
        } else {
            a.prefs.shortcuts.get_mut(id).enabled = on;
        }
    }
}

fn page_footer(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let bound = Id::ALL
        .into_iter()
        .filter(|id| a.prefs.shortcuts.get(*id).key.is_some())
        .count();
    let conflicts = conflict_count(a);
    ui.add_space(2.);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{bound}/5 {}", tr("đã gán", "assigned")))
                .size(11.5)
                .color(p.muted),
        );
        if conflicts > 0
            && ui
                .add(
                    Button::new(
                        RichText::new(format!("· {conflicts} {}", tr("xung đột", "conflicts")))
                            .size(11.5)
                            .color(p.warning),
                    )
                    .frame(false),
                )
                .on_hover_text(tr("Lọc danh sách xung đột", "Show only conflicts"))
                .clicked()
        {
            a.sc.filter = ScFilter::Conflict;
        }
        if a.sc.saved_filter.is_some()
            && ui
                .add(
                    Button::new(
                        RichText::new(tr("Bộ lọc cũ", "Old filter"))
                            .size(11.5)
                            .color(p.blue),
                    )
                    .frame(false),
                )
                .on_hover_text(tr(
                    "Khôi phục tìm kiếm và bộ lọc",
                    "Restore search and filter",
                ))
                .clicked()
        {
            if let Some((search, filter)) = a.sc.saved_filter.take() {
                a.sc.search = search;
                a.sc.filter = filter;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .button(RichText::new(tr("Khôi phục toàn bộ", "Restore all")).size(11.5))
                .clicked()
            {
                a.sc.confirm_all = true;
            }
        });
    });
}

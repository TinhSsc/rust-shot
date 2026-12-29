use super::settings_search::{settings_search_bar, settings_search_results};
use super::*;

pub(crate) fn settings_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let mut cmd = None;
    a.sc.bounds = ui.max_rect();
    let compact = ui.available_width() < 510.;
    let large = a.export_large();
    let show_sidebar = !compact && !large;
    let (close, searching) = settings_header(ui, a, &p, show_sidebar);
    if close {
        a.panel = Panel::None;
        a.section = false;
    }
    ui.separator();
    let items = options::group_items_cached(ui, a.prefs.lang);
    debug_assert_eq!(items.len(), options::PAGE_COUNT);
    let group = if a.group == EXPORT_GROUP || a.group >= items.len() {
        2
    } else {
        a.group
    };
    let export_mode = a.group == EXPORT_GROUP;
    if !export_mode && a.prefs.settings_page != group {
        a.prefs.settings_page = group;
    }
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
            cmd = settings_content(ui, a, &p, group, export_mode, searching).or(cmd.take());
        });
    });
    cmd
}

fn settings_header(
    ui: &mut Ui,
    a: &mut State,
    p: &theme::Palette,
    show_sidebar: bool,
) -> (bool, bool) {
    let t = a.prefs.lang.text();
    let collapsed = a.prefs.sidebar_collapsed;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.), Sense::hover());
    ui.painter().text(
        r.left_center() + vec2(6., 0.),
        Align2::LEFT_CENTER,
        t.settings,
        theme::strong(16.),
        p.text,
    );
    let close_x = r.right() - 15.;
    let buttons_left = close_x - 14.;
    let search_right = buttons_left - 8.;
    // With an expanded sidebar, start the search bar at the content column so
    // the header lines up with the two-column body instead of straddling the
    // sidebar separator. When collapsed or narrow, keep the compact title+search row.
    let search_left_min = if show_sidebar && !collapsed {
        r.left() + 148. + 12.
    } else {
        r.left() + 78.
    };
    let available = (search_right - search_left_min).max(0.);
    let searching = if available >= 80. {
        let rect = Rect::from_min_size(
            pos2(search_right - available, r.center().y - 16.),
            vec2(available, 32.),
        );
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            settings_search_bar(ui, a, p)
        })
        .inner
    } else {
        false
    };
    let close = header_button(ui, p, pos2(close_x, r.center().y), Icon::Close, t.close_2);
    (close, searching)
}

fn settings_content(
    ui: &mut Ui,
    a: &mut State,
    p: &theme::Palette,
    group: usize,
    export_mode: bool,
    searching: bool,
) -> Option<Command> {
    let mut cmd = None;
    if searching {
        settings_search_results(ui, a, p);
    } else if export_mode {
        cmd = a.export_page.and_then(|page| page(ui, a)).or(cmd.take());
    } else {
        let video = group == 2;
        let available = ui.available_height();
        ScrollArea::vertical()
            .max_height(if video {
                (available - 43.).max(64.)
            } else {
                available
            })
            .auto_shrink([false, !video])
            .id_salt(("settings", group))
            .show(ui, |ui| {
                if group == SHORTCUTS_GROUP {
                    cmd = options::show(ui, a).or(cmd.take());
                } else {
                    Frame::new()
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            cmd = options::show(ui, a).or(cmd.take());
                        });
                }
            });
        if video {
            let t = a.prefs.lang.text();
            let regions = if a.prefs.video.multi_source {
                a.sources.len().max(1)
            } else {
                1
            };
            let set = &a.prefs.export.draft;
            let count = options::file_count(set.enabled_count(), regions, a.prefs.sources);
            let limit = if regions > 1 {
                crate::core::export::MAX_OUTPUTS
            } else {
                set.limit()
            };
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{count} {}", t.flow_per_recording));
                if count > limit {
                    ui.colored_label(p.danger, format!("{} / {limit}", t.outputs_title));
                } else if a.video_draft_base.as_ref().is_some_and(|base| base == set) {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
                        Icon::Check.paint(ui, r.center(), p.blue, 12.);
                        ui.weak(t.changes_saved);
                    });
                }
            });
        }
    }
    cmd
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
    let bottom = ui.max_rect().bottom();
    let area = Rect::from_min_max(ui.cursor().min, pos2(ui.cursor().left() + side_w, bottom));
    ui.painter()
        .rect_filled(area, 6, p.well.gamma_multiply(0.42));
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
                        ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::hover());
                    let b = interactive_row(ui, p, r, name, sel);
                    if collapsed {
                        b.clone().on_hover_text(name.clone());
                    }
                    let icon_x = if collapsed {
                        r.center().x
                    } else {
                        r.left() + 14.
                    };
                    let instant = ui.style().animation_time <= 0.;
                    icon.paint_motion(
                        ui,
                        b.id,
                        pos2(icon_x, r.center().y),
                        if sel { p.blue } else { p.muted },
                        16.,
                        b.hovered(),
                        b.clicked(),
                        0.,
                        instant,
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
                let t = a.prefs.lang.text();
                let gap = (bottom - ui.cursor().top() - 38.).max(0.);
                ui.add_space(gap);
                let (r, _) = ui.allocate_exact_size(vec2(side_w, 32.), Sense::hover());
                let (icon, tip) = if collapsed {
                    (Icon::ChevronRight, t.expand_sidebar)
                } else {
                    (Icon::ChevronLeft, t.collapse_sidebar)
                };
                let response = interactive_row(ui, p, r, tip, false).on_hover_text(tip);
                icon.paint_motion(
                    ui,
                    response.id,
                    pos2(
                        if collapsed {
                            r.center().x
                        } else {
                            r.left() + 14.
                        },
                        r.center().y,
                    ),
                    p.muted,
                    16.,
                    response.hovered(),
                    response.clicked(),
                    0.,
                    ui.style().animation_time <= 0.,
                );
                if !collapsed {
                    label(
                        ui,
                        r.left_center() + vec2(30., 0.),
                        Align2::LEFT_CENTER,
                        t.collapse,
                        13.,
                        p.muted,
                    );
                }
                if response.clicked() {
                    a.prefs.sidebar_collapsed = !collapsed;
                }
            });
        });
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
            let instant = ui.style().animation_time <= 0.;
            icon.paint_motion(
                ui,
                b.id,
                pos2(r.left() + 18., cy),
                if b.hovered() { p.blue } else { p.muted },
                theme::MENU_ICON,
                b.hovered(),
                b.clicked(),
                0.,
                instant,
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
        super::super::motion::slide(ui, b.id.with("switch"), on, ui.style().animation_time <= 0.);
    let off = p.muted.lerp_to_gamma(p.surface, 0.18);
    let fill = off.lerp_to_gamma(p.blue, t);
    let knob = pos2(track.left() + 9.5 + 15. * t, cy);
    let radius = if b.is_pointer_button_down_on() {
        6.5
    } else {
        7.5
    };
    let painter = ui.painter();
    if b.hovered() {
        painter.rect_filled(track.expand(2.), 12, fill.gamma_multiply(0.16));
    }
    painter.rect_filled(track, 10, fill);
    let bounds = Rect::from_center_size(knob, Vec2::splat(radius * 2.));
    painter.add(p.elevation(2).as_shape(bounds, 8));
    painter.circle_filled(knob, radius, p.toggle_knob);
    b.clicked()
}

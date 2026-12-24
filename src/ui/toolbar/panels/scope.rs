use super::*;

pub(crate) fn choice(
    ui: &mut Ui,
    p: &theme::Palette,
    icon: Icon,
    title: &str,
    area: Region,
) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
    let b = interactive_row(ui, p, r, title, false);
    let x = r.left() + 38.;
    icon.paint_motion(
        ui,
        b.id,
        pos2(r.left() + 18., r.center().y),
        p.muted,
        16.,
        b.hovered(),
        b.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    let mut job = eframe::egui::text::LayoutJob::simple_singleline(
        title.to_owned(),
        theme::strong(14.),
        p.text,
    );
    job.wrap = eframe::egui::text::TextWrapping::truncate_at_width((r.width() - 48.).max(1.));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(x, r.top() + 4.), galley, p.text);
    label(
        ui,
        pos2(x, r.bottom() - 13.),
        Align2::LEFT_CENTER,
        &format!(
            "{} × {} px    ·    ({}, {})",
            area.w, area.h, area.x, area.y
        ),
        12.,
        p.muted,
    );
    b.clicked()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn scope_desc_row(
    ui: &mut Ui,
    p: &theme::Palette,
    icon: Icon,
    title: &str,
    desc: &str,
    checked: bool,
    enabled: bool,
    tip: &str,
) -> bool {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 44.), Sense::hover());
    let b = if enabled {
        interactive_row(ui, p, r, tip, checked)
    } else {
        super::platform_describe(ui, r, tip);
        ui.interact(r, ui.id().with(tip), Sense::hover())
    };
    let cy = r.center().y;
    let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.5) };
    let instant = ui.style().animation_time <= 0.;
    icon.paint_motion(
        ui,
        b.id,
        pos2(r.left() + 20., cy),
        dim(if b.hovered() && enabled {
            p.blue
        } else if checked {
            p.text
        } else {
            p.muted
        }),
        theme::MENU_ICON,
        b.hovered() && enabled,
        enabled && b.clicked(),
        0.,
        instant,
    );
    ui.painter().text(
        pos2(r.left() + 38., cy - 9.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(13.5),
        dim(p.text),
    );
    ui.painter().text(
        pos2(r.left() + 38., cy + 10.),
        Align2::LEFT_CENTER,
        desc,
        FontId::proportional(11.5),
        dim(p.muted),
    );
    if checked {
        Icon::Check.paint_motion(
            ui,
            b.id.with("check"),
            pos2(r.right() - 18., cy),
            p.blue,
            14.,
            b.hovered(),
            b.clicked(),
            0.,
            ui.style().animation_time <= 0.,
        );
    }
    enabled && b.clicked()
}

pub(crate) fn scope_menu(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let (p, t) = (theme::panels(ui), a.prefs.lang.text());
    let mut cmd = None;
    ui.spacing_mut().item_spacing.y = 3.;
    if a.scope_sub.is_some() {
        return scope_submenu(ui, a);
    }
    if close_row(ui, a.prefs.lang.text().scope, a.prefs.lang.text().close_2) {
        a.panel = Panel::None;
        return None;
    }
    if scope_desc_row(
        ui,
        &p,
        Icon::Maximize,
        t.scope_region,
        a.prefs.lang.text().drag_to_define_the_area,
        a.scope_kind == ScopeKind::Region,
        true,
        t.scope_region,
    ) {
        a.scope_kind = ScopeKind::Region;
        a.scope_sub = None;
        a.pending_window = None;
        a.selection_window = None;
        a.panel = Panel::None;
        a.selecting = true;
        a.folded = false;
    }
    if scope_desc_row(
        ui,
        &p,
        Icon::Window,
        t.scope_window,
        a.prefs.lang.text().choose_from_open_windows,
        a.scope_kind == ScopeKind::Window,
        true,
        t.scope_window,
    ) {
        a.scope_sub = Some(ScopeKind::Window);
    }
    if scope_desc_row(
        ui,
        &p,
        Icon::Monitor,
        t.screen,
        a.prefs.lang.text().capture_all_displays,
        a.scope_kind == ScopeKind::Screen,
        true,
        t.screen,
    ) {
        a.scope_kind = ScopeKind::Screen;
        a.pending_window = None;
        a.selection_window = None;
        cmd = Some(Command::Select(super::platform_screen()));
    }
    if super::platform_monitors().len() >= 2
        && scope_desc_row(
            ui,
            &p,
            Icon::Monitors,
            t.scope_monitor,
            a.prefs.lang.text().for_multi_monitor_setups,
            a.scope_kind == ScopeKind::Monitor,
            true,
            t.scope_monitor,
        )
    {
        a.scope_sub = Some(ScopeKind::Monitor);
    }
    let recent = recent_area(a);
    let recent_tip = if recent.is_some() {
        a.prefs.lang.text().most_recent
    } else {
        a.prefs.lang.text().no_recent_area_yet
    };
    if scope_desc_row(
        ui,
        &p,
        Icon::History,
        a.prefs.lang.text().most_recent,
        a.prefs.lang.text().reuse_the_previous_area,
        a.scope_kind == ScopeKind::Recent,
        recent.is_some(),
        recent_tip,
    ) {
        a.scope_kind = ScopeKind::Recent;
        a.scope_sub = None;
        a.pending_window = None;
        a.selection_window = None;
        if let Some(r) = recent {
            cmd = Some(Command::Select(r));
        }
    }
    if a.mode == Mode::Video
        && scope_desc_row(
            ui,
            &p,
            Icon::Grid,
            t.multi_region,
            t.multi_region_hint,
            a.prefs.video.multi_source,
            true,
            t.multi_region,
        )
    {
        a.set_multi_region(!a.prefs.video.multi_source);
    }
    if a.mode == Mode::Video && a.prefs.video.multi_source {
        ui.separator();
        source_list(ui, a);
    }
    cmd
}

fn source_list(ui: &mut Ui, a: &mut State) {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t.sources_list).strong().size(12.));
        ui.label(
            RichText::new(a.sources.len().to_string())
                .size(12.)
                .color(p.muted),
        );
    });
    let instant = ui.style().animation_time <= 0.;
    let rows: Vec<(u64, String, Region, bool)> = a
        .sources
        .sources
        .iter()
        .map(|s| {
            (
                s.id,
                s.label.clone(),
                s.area,
                a.sources.selected == Some(s.id),
            )
        })
        .collect();
    let mut select = None;
    let mut remove = None;
    for (id, label, area, selected) in rows {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::hover());
        let b = interactive_row(ui, &p, r, &label, selected);
        ui.painter().text(
            pos2(r.left() + 12., r.center().y),
            Align2::LEFT_CENTER,
            format!("{label}   {}×{}   ({}, {})", area.w, area.h, area.x, area.y),
            FontId::proportional(12.5),
            if selected { p.text } else { p.muted },
        );
        let tr = Rect::from_center_size(pos2(r.right() - 16., r.center().y), vec2(24., 24.));
        let tb = ui.interact(tr, ui.id().with(("remove-source", id)), Sense::click());
        Icon::Trash.paint_motion(
            ui,
            tb.id,
            tr.center(),
            if tb.hovered() { p.text } else { p.muted },
            13.,
            tb.hovered(),
            tb.clicked(),
            0.,
            instant,
        );
        if tb.clicked() {
            remove = Some(id);
        } else if b.clicked() {
            select = Some(id);
        }
    }
    if let Some(id) = remove {
        a.sources.remove(id);
        sync_selected_source(a);
    } else if let Some(id) = select {
        if a.sources.select(id) {
            sync_selected_source(a);
        }
    }
}

fn sync_selected_source(a: &mut State) {
    let selected = a.sources.selected();
    a.selection = selected.map(|s| s.area);
    a.selection_window = selected
        .and_then(|s| s.identity.as_deref())
        .and_then(|id| id.parse::<u64>().ok());
}

fn recent_area(a: &State) -> Option<Region> {
    a.selection.or(a.prefs.area).filter(|r| {
        let monitors = super::platform_monitors();
        monitors.is_empty() || monitors.iter().any(|m| r.intersection(*m) == Some(*r))
    })
}

fn scope_submenu(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let mut cmd = None;
    let sub = a.scope_sub?;

    let window = sub == ScopeKind::Window;
    if menu_row(
        ui,
        &p,
        Icon::ArrowLeft,
        if window {
            t.scope_window
        } else {
            t.scope_monitor
        },
        false,
    ) {
        a.scope_sub = None;
        return None;
    }
    ui.separator();
    if window {
        if a.windows.is_empty() {
            ui.label(crate::i18n::text(vi).no_available_windows);
        }
        let mut picked = None;
        for (i, (name, r)) in a.windows.iter().enumerate() {
            if choice(ui, &p, Icon::Window, name, *r) {
                picked = Some((*r, a.window_ids.get(i).copied()));
                break;
            }
        }
        if let Some((r, id)) = picked {
            a.pending_window = id.filter(|id| *id != 0);
            cmd = Some(Command::Select(r));
        }
    } else {
        for (i, r) in super::platform_monitors().into_iter().enumerate() {
            let primary = if r.x == 0 && r.y == 0 {
                crate::i18n::text(vi).primary
            } else {
                ""
            };
            let name = format!("{} {}{}", crate::i18n::text(vi).display, i + 1, primary);
            if choice(ui, &p, Icon::Monitor, &name, r) {
                cmd = Some(Command::Select(r));
            }
        }
    }
    if cmd.is_some() {
        a.scope_kind = sub;
        a.scope_sub = None;
    }
    cmd
}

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
    let recent_desc = match recent {
        Some(r) => area_description(r, t),
        None => t.reuse_the_previous_area.to_owned(),
    };
    let recent_tip = match recent {
        Some(r) => format!("{} · {}×{} · ({}, {})", t.most_recent, r.w, r.h, r.x, r.y),
        None => t.no_recent_area_yet.to_owned(),
    };
    if scope_desc_row(
        ui,
        &p,
        Icon::History,
        a.prefs.lang.text().most_recent,
        &recent_desc,
        a.scope_kind == ScopeKind::Recent,
        recent.is_some(),
        &recent_tip,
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
    if a.multi_region() {
        ui.separator();
        source_list(ui, a);
    }
    preflight_section(ui, a);
    cmd
}

fn preflight_section(ui: &mut Ui, a: &State) {
    if a.mode != Mode::Video || (a.selection.is_none() && a.sources.selected().is_none()) {
        return;
    }
    let p = theme::panels(ui);
    let t = a.prefs.lang.text();
    ui.separator();
    ui.label(RichText::new(t.preflight_title).strong().size(12.));
    match a.preflight() {
        Some(pf) => {
            for s in &pf.sources {
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "{} · {} · {}×{}",
                            s.label, s.kind, s.area.w, s.area.h
                        ))
                        .size(12.),
                    )
                    .truncate(),
                );
            }
            ui.label(RichText::new(t.preflight_outputs).size(11.5).color(p.muted));
            for o in &pf.outputs {
                let audio = if o.audio { t.audio } else { t.no_audio_short };
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "{} · {}×{} · {} FPS · {}",
                            o.name, o.width, o.height, o.fps, audio
                        ))
                        .size(12.),
                    )
                    .truncate(),
                );
            }
            ui.label(
                RichText::new(format!("{} {} {}", t.preflight_files, pf.files, t.files))
                    .size(12.)
                    .color(p.text),
            );
            if pf.sources.len() > 1 {
                ui.label(
                    RichText::new(t.hint_multi_sources)
                        .size(11.5)
                        .color(p.muted),
                );
            }
            if pf.files > 1 {
                ui.label(
                    RichText::new(format!(
                        "{} {} {}",
                        t.hint_multi_profiles, pf.files, t.files
                    ))
                    .size(11.5)
                    .color(p.muted),
                );
            }
        }
        None => {
            ui.label(RichText::new(t.preflight_failed).size(11.5).color(p.muted));
        }
    }
}

pub(crate) fn replace_source(a: &mut State, id: u64, area: Region) -> bool {
    if a.selection.is_none() {
        return false;
    }
    let Some(current) = a
        .sources
        .sources
        .iter()
        .find(|s| s.id == id)
        .map(|s| s.area)
    else {
        return false;
    };
    if current == area {
        return false;
    }
    let identity = a.selection_window.map(|id| id.to_string());
    let previous = a.sources.selected;
    if !a.sources.select(id) {
        return false;
    }
    let changed = a.sources.update_selected_source(area, identity);
    if changed {
        sync_selected_source(a);
    } else {
        a.sources.selected = previous;
    }
    changed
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
    let rows: Vec<(u64, String, Region, bool, crate::core::source::SourceKind)> = a
        .sources
        .sources
        .iter()
        .map(|s| {
            (
                s.id,
                s.label.clone(),
                s.area,
                a.sources.selected == Some(s.id),
                s.kind,
            )
        })
        .collect();
    let mut select = None;
    let mut remove = None;
    let mut replace = None;
    for (id, label, area, selected, kind) in rows {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::hover());
        let b = interactive_row(ui, &p, r, t.select_source, selected);
        let kind_label = source_kind_label(kind, area, t);
        ui.painter().text(
            pos2(r.left() + 12., r.center().y),
            Align2::LEFT_CENTER,
            format!(
                "{label}   {}×{}   ({}, {})   · {kind_label}",
                area.w, area.h, area.x, area.y
            ),
            FontId::proportional(12.5),
            if selected { p.text } else { p.muted },
        );
        if let Some(new_area) = a.selection.filter(|r| *r != area) {
            let swap = Rect::from_center_size(pos2(r.right() - 42., r.center().y), vec2(24., 24.));
            let sb = ui.interact(swap, ui.id().with(("replace-source", id)), Sense::click());
            Icon::Reset.paint_motion(
                ui,
                sb.id,
                swap.center(),
                if sb.hovered() { p.text } else { p.muted },
                13.,
                sb.hovered(),
                sb.clicked(),
                0.,
                instant,
            );
            crate::platform::tooltips::describe(ui, swap, t.replace_source);
            if sb.clicked() {
                replace = Some((id, new_area));
            }
        }
        let trash = Rect::from_center_size(pos2(r.right() - 16., r.center().y), vec2(24., 24.));
        let tb = ui.interact(trash, ui.id().with(("remove-source", id)), Sense::click());
        Icon::Trash.paint_motion(
            ui,
            tb.id,
            trash.center(),
            if tb.hovered() { p.text } else { p.muted },
            13.,
            tb.hovered(),
            tb.clicked(),
            0.,
            instant,
        );
        crate::platform::tooltips::describe(ui, trash, t.remove_source);
        if tb.clicked() {
            remove = Some(id);
        } else if b.clicked() {
            select = Some(id);
        }
    }
    if let Some((id, area)) = replace {
        replace_source(a, id, area);
    } else if let Some(id) = remove {
        a.sources.remove(id);
        sync_selected_source(a);
    } else if let Some(id) = select {
        if a.sources.select(id) {
            sync_selected_source(a);
        }
    }
    if a.sources.len() > 1 {
        ui.label(
            RichText::new(format!("{} {}", t.sources_kept, a.sources.len()))
                .size(11.5)
                .color(p.warning),
        );
    }
}

fn sync_selected_source(a: &mut State) {
    let selected = a.sources.selected();
    a.selection = selected.map(|s| s.area);
    a.selection_window = selected
        .and_then(|s| s.identity.as_deref())
        .and_then(|id| id.parse::<u64>().ok());
}

pub(crate) fn recent_area(a: &State) -> Option<Region> {
    a.selection.or(a.prefs.area).filter(|r| {
        let monitors = super::platform_monitors();
        monitors.is_empty() || monitors.iter().any(|m| r.intersection(*m) == Some(*r))
    })
}

pub(crate) fn area_description(r: Region, t: &crate::i18n::Text) -> String {
    let monitors = super::platform_monitors();
    let full = monitors.contains(&r) || r == super::platform_screen();
    let kind = if full { t.screen } else { t.flow_short };
    format!("{kind} · {}×{}", r.w, r.h)
}

pub(crate) fn source_kind_label(
    kind: crate::core::source::SourceKind,
    area: Region,
    t: &crate::i18n::Text,
) -> String {
    use crate::core::source::SourceKind;
    let monitors = super::platform_monitors();
    if monitors.contains(&area) || area == super::platform_screen() {
        return t.screen.to_owned();
    }
    match kind {
        SourceKind::Window => t.scope_window.to_owned(),
        SourceKind::Screen => t.screen.to_owned(),
        SourceKind::Monitor => t.display.to_owned(),
        SourceKind::Region | SourceKind::Recent => t.flow_short.to_owned(),
    }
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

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

/// One selectable source entry rendered as a pill in the scope grid.
struct ScopeOption {
    icon: Icon,
    title: String,
    desc: String,
    checked: bool,
    enabled: bool,
}

fn scope_pill(
    ui: &mut Ui,
    p: &theme::Palette,
    o: &ScopeOption,
    id: Id,
    r: Rect,
    instant: bool,
) -> bool {
    let b = ui.interact(r, id, Sense::click());
    crate::platform::tooltips::describe(ui, r, &o.desc);
    let hovered = b.hovered() && o.enabled;
    ui.painter().rect_filled(
        r,
        theme::PILL_RADIUS,
        if o.checked {
            p.tab_active
        } else if hovered {
            p.well
        } else {
            p.well.gamma_multiply(0.6)
        },
    );
    ui.painter().rect_stroke(
        r,
        theme::PILL_RADIUS,
        Stroke::new(
            1_f32,
            p.edge.gamma_multiply(if o.checked { 0.9 } else { 0.6 }),
        ),
        StrokeKind::Inside,
    );
    let dim = |c: Color32| if o.enabled { c } else { c.gamma_multiply(0.5) };
    let text_color = if o.checked { p.blue } else { p.text };
    // Lay out the label on a single line (no wrapping) and shrink the font only
    // when the cell is too narrow for icon + label + chevron.
    let layout = |ui: &Ui, size: f32, wrap: Option<f32>| {
        let mut job = eframe::egui::text::LayoutJob::simple_singleline(
            o.title.clone(),
            theme::strong(size),
            text_color,
        );
        if let Some(w) = wrap {
            job.wrap = eframe::egui::text::TextWrapping::truncate_at_width(w);
        }
        ui.painter().layout_job(job)
    };
    let mut chevron = true;
    let mut icon_cx = r.left() + 18.;
    let mut text_x = r.left() + 32.;
    let mut fit_w = (r.right() - 30. - text_x).max(1.);
    let mut size = 13.;
    let mut galley = layout(ui, size, None);
    while galley.size().x > fit_w && size > 10. {
        size -= 0.5;
        galley = layout(ui, size, None);
    }
    if galley.size().x > fit_w {
        // Still too narrow: drop the chevron and tighten the padding. Never
        // wrap or cut the label unless even the smallest size overflows.
        chevron = false;
        icon_cx = r.left() + 14.;
        text_x = r.left() + 26.;
        fit_w = (r.right() - 8. - text_x).max(1.);
        while galley.size().x > fit_w && size > 8. {
            size -= 0.5;
            galley = layout(ui, size, None);
        }
        if galley.size().x > fit_w {
            galley = layout(ui, size, Some(fit_w));
        }
    }
    o.icon.paint_motion(
        ui,
        b.id.with("icon"),
        pos2(icon_cx, r.center().y),
        dim(if o.checked {
            p.blue
        } else if hovered {
            p.text
        } else {
            p.muted
        }),
        theme::MENU_ICON,
        hovered,
        hovered && b.clicked(),
        0.,
        instant,
    );
    let galley_y = r.center().y - galley.size().y * 0.5;
    ui.painter()
        .galley(pos2(text_x, galley_y), galley, dim(p.text));
    if chevron {
        Icon::ChevronDown.paint_motion(
            ui,
            b.id.with("chevron"),
            pos2(r.right() - 14., r.center().y),
            dim(if o.checked { p.blue } else { p.muted }),
            13.,
            hovered,
            false,
            0.,
            instant,
        );
    }
    b.clicked() && o.enabled
}

fn scope_grid(ui: &mut Ui, p: &theme::Palette, opts: &[ScopeOption]) -> Option<usize> {
    let instant = ui.style().animation_time <= 0.;
    let gap = 6.;
    let cols = if ui.available_width() >= 300. { 2 } else { 1 };
    let cell_w = ((ui.available_width() - gap * (cols as f32 - 1.)) / cols as f32).max(120.);
    let mut picked = None;
    let mut i = 0;
    while i < opts.len() {
        let end = (i + cols).min(opts.len());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (k, o) in opts[i..end].iter().enumerate() {
                let j = i + k;
                // A lone pill on the last row takes the full row so the grid
                // stays balanced and its label has room on one line.
                let w = if end - i == 1 {
                    ui.available_width()
                } else {
                    cell_w
                };
                let (r, _) = ui.allocate_exact_size(vec2(w, 44.), Sense::hover());
                let id = ui.id().with(("scope-grid", j));
                if scope_pill(ui, p, o, id, r, instant) {
                    picked = Some(j);
                }
            }
        });
        i += cols;
    }
    picked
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
    let recent = recent_area(a);
    let recent_desc = match recent {
        Some(r) => area_description(r, t),
        None => t.reuse_the_previous_area.to_owned(),
    };
    let mut opts = vec![
        ScopeOption {
            icon: Icon::Maximize,
            title: t.scope_region.to_owned(),
            desc: t.drag_to_define_the_area.to_owned(),
            checked: a.scope_kind == ScopeKind::Region,
            enabled: true,
        },
        ScopeOption {
            icon: Icon::Window,
            title: t.scope_window.to_owned(),
            desc: t.choose_from_open_windows.to_owned(),
            checked: a.scope_kind == ScopeKind::Window,
            enabled: true,
        },
        ScopeOption {
            icon: Icon::Monitor,
            title: t.screen.to_owned(),
            desc: t.capture_all_displays.to_owned(),
            checked: a.scope_kind == ScopeKind::Screen,
            enabled: true,
        },
    ];
    if super::platform_monitors().len() >= 2 {
        opts.push(ScopeOption {
            icon: Icon::Monitors,
            title: t.scope_monitor.to_owned(),
            desc: t.for_multi_monitor_setups.to_owned(),
            checked: a.scope_kind == ScopeKind::Monitor,
            enabled: true,
        });
    }
    opts.push(ScopeOption {
        icon: Icon::History,
        title: a.prefs.lang.text().most_recent.to_owned(),
        desc: recent_desc,
        checked: a.scope_kind == ScopeKind::Recent,
        enabled: recent.is_some(),
    });
    if a.mode == Mode::Video {
        opts.push(ScopeOption {
            icon: Icon::Grid,
            title: t.multi_region.to_owned(),
            desc: t.multi_region_hint.to_owned(),
            checked: a.prefs.video.multi_source,
            enabled: true,
        });
    }
    match scope_grid(ui, &p, &opts) {
        Some(0) => {
            a.scope_kind = ScopeKind::Region;
            a.scope_sub = None;
            a.pending_window = None;
            a.selection_window = None;
            a.panel = Panel::None;
            a.selecting = true;
            a.expand_nav();
        }
        Some(1) => a.scope_sub = Some(ScopeKind::Window),
        Some(2) => {
            a.scope_kind = ScopeKind::Screen;
            a.pending_window = None;
            a.selection_window = None;
            cmd = Some(Command::Select(super::platform_screen()));
        }
        Some(3) if super::platform_monitors().len() >= 2 => a.scope_sub = Some(ScopeKind::Monitor),
        Some(i) => {
            if a.mode == Mode::Video && i == opts.len() - 1 {
                a.set_multi_region(!a.prefs.video.multi_source);
            } else {
                a.scope_kind = ScopeKind::Recent;
                a.scope_sub = None;
                a.pending_window = None;
                a.selection_window = None;
                if let Some(r) = recent {
                    cmd = Some(Command::Select(r));
                }
            }
        }
        None => {}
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

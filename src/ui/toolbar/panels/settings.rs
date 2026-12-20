use super::*;

pub(crate) fn settings_panel(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let p = theme::panels(ui);
    let mut cmd = None;
    a.sc.bounds = ui.max_rect();
    let compact = ui.available_width() < 510.;
    let large = a.export_large();
    let show_sidebar = !compact && !large;
    let (close, toggle_clicked, searching) = settings_header(ui, a, &p, show_sidebar);
    if close {
        a.panel = Panel::None;
        a.section = false;
    }
    if toggle_clicked {
        a.prefs.sidebar_collapsed = !a.prefs.sidebar_collapsed;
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
) -> (bool, bool, bool) {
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
    let buttons_left = if show_sidebar {
        close_x - 32. - 14.
    } else {
        close_x - 14.
    };
    let search_right = buttons_left - 8.;
    let search_left_min = r.left() + 78.;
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
    let mut toggle_clicked = false;
    if show_sidebar {
        let (icon, tip) = if collapsed {
            (Icon::ChevronRight, t.expand_sidebar)
        } else {
            (Icon::ChevronLeft, t.collapse_sidebar)
        };
        toggle_clicked = header_button(ui, p, pos2(close_x - 32., r.center().y), icon, tip);
    }
    (close, toggle_clicked, searching)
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
    let mut cmd = None;
    ui.spacing_mut().item_spacing.y = 3.;
    if close_row(
        ui,
        crate::i18n::text(vi).more_2,
        crate::i18n::text(vi).close_2,
    ) {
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
        && menu_row(
            ui,
            &p,
            Icon::ChevronLeft,
            crate::i18n::text(vi).collapse_2,
            false,
        )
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
    let t = lang.text();
    ui.spacing_mut().item_spacing.y = 4.;
    if close_row(ui, t.audio_2, t.close_2) {
        a.panel = Panel::None;
        return None;
    }
    if !crate::settings::Settings::audio_available() {
        ui.label(RichText::new(t.audio_not_supported).size(13.).color(p.text));
        ui.label(
            RichText::new(
                t.microphone_and_system_audio_are_not_captured_in_this_build_saved_choices_are_kept,
            )
            .size(12.)
            .color(p.muted),
        );
        return None;
    }
    if toggle_row(ui, &p, Some(Icon::Mic), t.microphone, a.prefs.video.mic) {
        a.prefs.video.mic = !a.prefs.video.mic;
    }
    if a.prefs.video.mic {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.audio_device).size(12.).color(p.muted));
            combo("audio-mic-device")
                .selected_text(device_label(
                    crate::features::recording::audio::Source::Mic,
                    a.prefs.video.mic_device.as_deref(),
                    t,
                ))
                .width(180.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut a.prefs.video.mic_device, None, t.default);
                    for d in crate::features::recording::audio::list_devices(
                        crate::features::recording::audio::Source::Mic,
                    ) {
                        ui.selectable_value(
                            &mut a.prefs.video.mic_device,
                            Some(d.id.clone()),
                            d.name,
                        );
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.volume).size(12.).color(p.muted));
            ui.add(
                Slider::new(&mut a.prefs.video.mic_volume, 0..=100)
                    .suffix("%")
                    .show_value(true),
            );
        });
        if ui.button(t.audio_test).clicked() {
            let dev = a.prefs.video.mic_device.clone();
            spawn_probe(a, crate::features::recording::audio::Source::Mic, dev);
        }
        probe_meter(ui, a, &p, t, crate::features::recording::audio::Source::Mic);
    }
    ui.separator();
    if toggle_row(ui, &p, None, t.system_audio, a.prefs.video.system_audio) {
        a.prefs.video.system_audio = !a.prefs.video.system_audio;
    }
    if a.prefs.video.system_audio {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.audio_device).size(12.).color(p.muted));
            combo("audio-sys-device")
                .selected_text(device_label(
                    crate::features::recording::audio::Source::System,
                    a.prefs.video.system_device.as_deref(),
                    t,
                ))
                .width(180.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut a.prefs.video.system_device, None, t.default);
                    for d in crate::features::recording::audio::list_devices(
                        crate::features::recording::audio::Source::System,
                    ) {
                        ui.selectable_value(
                            &mut a.prefs.video.system_device,
                            Some(d.id.clone()),
                            d.name,
                        );
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.volume).size(12.).color(p.muted));
            ui.add(
                Slider::new(&mut a.prefs.video.system_volume, 0..=100)
                    .suffix("%")
                    .show_value(true),
            );
        });
        if ui.button(t.audio_test).clicked() {
            let dev = a.prefs.video.system_device.clone();
            spawn_probe(a, crate::features::recording::audio::Source::System, dev);
        }
        probe_meter(
            ui,
            a,
            &p,
            t,
            crate::features::recording::audio::Source::System,
        );
    }
    ui.separator();
    if toggle_row(ui, &p, None, t.audio_split_track, a.prefs.video.split_track) {
        a.prefs.video.split_track = !a.prefs.video.split_track;
    }
    None
}

fn device_label(
    source: crate::features::recording::audio::Source,
    id: Option<&str>,
    t: &crate::i18n::Text,
) -> String {
    match id {
        None => t.default.to_owned(),
        Some(id) => crate::features::recording::audio::list_devices(source)
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.name)
            .unwrap_or_else(|| t.default.to_owned()),
    }
}

fn spawn_probe(
    a: &mut State,
    source: crate::features::recording::audio::Source,
    device: Option<String>,
) {
    let slot = a.audio_probe.clone();
    std::thread::spawn(move || {
        let peak = crate::features::recording::audio::probe_level(source, device.as_deref(), 1500)
            .unwrap_or(0.);
        if let Ok(mut g) = slot.lock() {
            *g = Some((Instant::now(), peak));
        }
    });
}

fn probe_meter(
    ui: &mut Ui,
    a: &State,
    p: &theme::Palette,
    t: &crate::i18n::Text,
    source: crate::features::recording::audio::Source,
) {
    let value = a
        .audio_probe
        .lock()
        .ok()
        .and_then(|g| *g)
        .filter(|(at, _)| at.elapsed() < std::time::Duration::from_secs(3))
        .map(|(_, v)| v);
    let Some(peak) = value else {
        return;
    };
    let _ = source;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t.audio_level).size(12.).color(p.muted));
        let (rect, _) = ui.allocate_exact_size(vec2(140., 8.), Sense::hover());
        ui.painter().rect_filled(rect, 4, p.well);
        let w = (rect.width() * peak.clamp(0., 1.)).max(0.);
        if w > 0. {
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, vec2(w, rect.height())),
                4,
                p.blue,
            );
        }
    });
}

fn settings_search_bar(ui: &mut Ui, a: &mut State, p: &theme::Palette) -> bool {
    let lang = a.prefs.lang;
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
                        .hint_text(lang.text().search_settings)
                        .desired_width(edit_w)
                        .margin(Margin::symmetric(0, 2)),
                );
                if !query.is_empty() {
                    let (r, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
                    let b = interactive_row(ui, p, r, lang.text().clear_search, false);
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
    let hits = options::search_hits(&a.settings_search, lang == Language::Vi);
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
                    Icon::ChevronRight.paint(ui, pos2(r.right() - 14., r.center().y), p.muted, 12.);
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
                    let icon_x = if collapsed {
                        r.center().x
                    } else {
                        r.left() + 14.
                    };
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

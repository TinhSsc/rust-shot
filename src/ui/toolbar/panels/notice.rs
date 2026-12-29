use super::*;

pub(crate) fn notice_card(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let card = ui.max_rect();
    let txt = a.prefs.lang.text();
    let p = theme::active(ui.ctx());
    let quit = a.confirm_open();
    let to_tray = a.panel == Panel::StopAndHide;
    if !quit && a.visible_notice_index().is_none() {
        return bell_card(ui, a, a.prefs.lang);
    }
    if !quit && a.visible_notice().is_some_and(|n| n.ffmpeg) {
        return ffmpeg_card(ui, a, card, &p);
    }
    let mut prompt = prompt_notice(a.prefs.lang, to_tray);
    let n = if quit {
        &mut prompt
    } else {
        let idx = a.visible_notice_index()?;
        &mut a.notices[idx]
    };
    let notice_id = n.id;
    let pending_image = n.kind == NoticeKind::Pending && n.image.is_some();
    if !n.rows.is_empty() && !quit {
        let title = n.title.clone();
        let rows = n.rows.clone();
        return notice_rows(ui, a, card, &p, &title, &rows);
    }
    let hovered = ui.rect_contains_pointer(card);
    if !quit {
        a.notice_hover = hovered;
        a.notice_paused = hovered && ui.input(|i| i.pointer.any_down());
    }
    let y = card.center().y;
    let collapse = Rect::from_center_size(pos2(card.right() - 58., y), vec2(28., 28.));
    if !quit && !pending_image {
        ui.painter().text(
            collapse.center(),
            Align2::CENTER_CENTER,
            "−",
            theme::strong(16.),
            p.muted,
        );
        if hit(ui, collapse, txt.notice_minimize, &p).clicked() {
            n.collapsed = true;
            n.shown = std::time::Duration::ZERO;
            return None;
        }
    }
    let close = Rect::from_center_size(pos2(card.right() - 24., y), vec2(32., 32.));
    let close_btn = hit(ui, close, txt.close, &p);
    Icon::Close.paint_motion(
        ui,
        close_btn.id,
        close.center(),
        p.text,
        17.,
        close_btn.hovered(),
        close_btn.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    if close_btn.clicked() {
        if quit {
            a.panel = Panel::None;
        } else if pending_image && a.confirm_discard != Some(notice_id) {
            a.confirm_discard = Some(notice_id);
        } else if pending_image {
            a.confirm_discard = None;
            a.notices.retain(|x| x.id != notice_id);
        } else {
            if matches!(n.retry, Some((Mode::Video, _))) {
                a.failed_video = None;
            }
            a.notices.retain(|x| x.id != notice_id);
        }
        return None;
    }
    let (icon, color) = if n.error {
        (Icon::Warning, p.warning)
    } else {
        (Icon::Check, p.blue)
    };
    let preview = n.image.as_ref().filter(|_| a.prefs.preview);
    if let Some(img) = preview {
        let tex = preview_texture(ui, img);
        let target = Rect::from_center_size(pos2(card.left() + 36., y), tex.size_vec2() * 0.5);
        ui.painter().image(
            tex.id(),
            target,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            theme::IMAGE_TINT,
        );
    }
    let center = if preview.is_some() {
        pos2(card.left() + 63., y + 15.)
    } else {
        pos2(card.left() + 25., y)
    };
    let icon_instant = ui.style().animation_time <= 0.;
    icon.paint_reveal_once(
        ui,
        eframe::egui::Id::new(("notice.icon", notice_id, icon as u8)),
        center,
        color,
        20.,
        icon_instant,
    );

    let mut right = card.right() - 45.;
    let mut command = None;
    let mut action = |title: &str, cmd: Command| {
        let width = if card.width() < 400. { 88. } else { 112. };
        right -= width;
        let r = rect(right, y - 18., width, 36.);
        right -= 6.;
        ui.painter().rect_filled(r, 16, p.tab_active);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            title,
            theme::strong(14.),
            p.blue,
        );
        if hit(ui, r, title, &p).clicked() {
            command = Some(cmd);
        }
    };
    if quit {
        action(
            a.prefs.lang.text().stop,
            if to_tray {
                Command::StopAndHide
            } else {
                Command::Exit
            },
        );
        action(txt.cancel, Command::Dismiss);
    } else if n.kind == NoticeKind::Update {
        action(txt.update_view, Command::OpenUpdatePanel);
    } else if n.shortcuts {
        action(txt.restore_shortcuts, Command::RestoreShortcuts);
        action(txt.open_shortcuts, Command::OpenShortcuts);
    } else if a.save_pending && (n.error || n.kind == NoticeKind::Warning) {
        action(txt.retry, Command::RetrySave);
    } else if let Some((mode, _)) = n.retry {
        if mode == Mode::Photo && !a.processing && a.countdown.is_none() {
            action(txt.reselect, Command::Reset);
        }
    } else if n.error && n.image.is_some() {
        if let Some(img) = &n.image {
            let manual = !n.copy_failed && !n.save_failed;
            if n.copy_failed || manual {
                action(
                    if manual { txt.copy } else { txt.retry_copy },
                    Command::CopyImage(img.clone()),
                );
            }
            if n.save_failed || manual {
                action(
                    if manual { txt.save_image } else { txt.save_as },
                    Command::SaveAs(img.clone()),
                );
            }
        }
    } else if let Some(path) = &n.path {
        let title = if path.extension().is_some_and(|e| e == "mp4") {
            txt.open_video
        } else {
            txt.open_image
        };
        action(title, Command::Open(path.clone()));
    }
    let left = card.left() + if preview.is_some() { 78. } else { 46. };
    let text = Rect::from_min_max(pos2(left, card.top() + 6.), pos2(right, card.bottom() - 6.));
    let paint = ui.painter().with_clip_rect(text);
    paint.text(
        pos2(left, y - 16.),
        Align2::LEFT_CENTER,
        &n.title,
        theme::strong(15.),
        p.text,
    );
    paint.text(
        pos2(left, y + 10.),
        Align2::LEFT_CENTER,
        &n.message,
        FontId::proportional(14.),
        p.text,
    );
    ui.interact(text, Id::new("notice.detail"), Sense::hover())
        .on_hover_text(&n.message);
    if matches!(command, Some(Command::Reset)) {
        a.set_mode(Mode::Photo);
        a.notices.pop();
    }
    command
}

pub(crate) fn notice_rows(
    ui: &mut Ui,
    a: &mut State,
    card: Rect,
    p: &theme::Palette,
    title: &str,
    rows: &[NoticeRow],
) -> Option<Command> {
    let t = a.prefs.lang.text();
    let idx = a.visible_notice_index()?;
    let message = a.notices[idx].message.clone();
    let id = a.notices[idx].id;
    a.notice_hover = ui.rect_contains_pointer(card);
    a.notice_paused = a.notice_hover && ui.input(|i| i.pointer.any_down());
    let mut cmd = None;
    let failed = rows.iter().find(|r| r.error.is_some());
    let (icon, color) = if failed.is_some() {
        (Icon::Warning, p.warning)
    } else {
        (Icon::Check, p.blue)
    };
    let left = card.left() + 14.;
    let top = card.top();
    let close = Rect::from_center_size(pos2(card.right() - 23., top + 22.), vec2(32., 32.));
    let response = hit(ui, close, t.close, p);
    Icon::Close.paint_motion(
        ui,
        response.id,
        close.center(),
        p.text,
        16.,
        response.hovered(),
        response.clicked(),
        0.,
        true,
    );
    if response.clicked() {
        a.notices.remove(idx);
        return None;
    }
    icon.paint_reveal_once(
        ui,
        Id::new(("session", id)),
        pos2(left + 10., top + 22.),
        color,
        19.,
        ui.style().animation_time <= 0.,
    );
    let header = rect(left + 28., top + 6., card.width() - 88., 60.);
    let painter = ui.painter().with_clip_rect(header);
    painter.text(
        header.left_top() + vec2(0., 16.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(15.),
        p.text,
    );
    let info = match failed {
        Some(row) if row.path.is_some() => format!("{} · {}", t.missing_sound, row.label),
        Some(row) if row.retry.is_none() => format!("{} · {}", t.flow_missing, row.label),
        Some(row) => format!(
            "{} · {}",
            row.label,
            row.error.as_deref().unwrap_or_default()
        ),
        None => message,
    };
    painter.text(
        header.left_top() + vec2(0., 41.),
        Align2::LEFT_CENTER,
        &info,
        FontId::proportional(12.),
        p.muted,
    );
    ui.interact(header, Id::new(("summary", id)), Sense::hover())
        .on_hover_text(info);
    let list = rect(left, top + 66., card.width() - 28., card.height() - 120.);
    let mut body = ui.new_child(
        eframe::egui::UiBuilder::new()
            .max_rect(list)
            .layout(eframe::egui::Layout::top_down(eframe::egui::Align::Min)),
    );
    body.spacing_mut().item_spacing.y = 0.;
    eframe::egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(list.height())
        .show(&mut body, |ui| {
            for (i, row) in rows.iter().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_min_height(37.);
                        let (status, color) = if row.error.is_some() && row.path.is_some() {
                            (t.missing_sound, p.warning)
                        } else if row.error.is_some() {
                            (t.flow_error, p.danger)
                        } else {
                            (t.flow_saved, p.blue)
                        };
                        let tip = row
                            .error
                            .clone()
                            .or_else(|| row.path.as_ref().map(|p| p.display().to_string()))
                            .unwrap_or_default();
                        ui.add_sized(
                            [(ui.available_width() - 180.).max(60.), 34.],
                            eframe::egui::Label::new(&row.label).truncate(),
                        )
                        .on_hover_text(tip);
                        ui.colored_label(color, status);
                        if let Some(path) = &row.path {
                            if ui.link(t.open_path).clicked() {
                                cmd = Some(Command::Open(path.clone()));
                            }
                            ui.menu_button("⋯", |ui| {
                                if ui.button(t.copy_path).clicked() {
                                    cmd = Some(Command::CopyPath(path.clone()));
                                    ui.close_menu();
                                }
                                if ui.button(t.reveal_path).clicked() {
                                    cmd = Some(Command::Reveal(path.clone()));
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                });
            }
        });
    let mut action_x = left;
    if let Some(session) = rows.iter().find_map(|row| row.retry.as_ref()) {
        let r = rect(action_x, card.bottom() - 44., 112., 32.);
        ui.painter().rect_filled(r, 10, p.blue);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            t.retry,
            theme::strong(14.),
            p.on_accent,
        );
        if hit(ui, r, t.retry, p).clicked() {
            cmd = Some(Command::RetryDeferred(session.clone()));
            a.notices.remove(idx);
        }
        action_x += 120.;
    }
    if let Some(path) = rows.iter().find_map(|r| r.path.as_ref()) {
        let r = rect(action_x, card.bottom() - 44., 140., 32.);
        let label = if rows.len() == 1 {
            t.flow_view
        } else {
            t.flow_files
        };
        ui.painter().rect_filled(r, 16, p.tab_active);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            theme::strong(14.),
            p.blue,
        );
        if hit(ui, r, label, p).clicked() {
            cmd = Some(if rows.len() == 1 {
                Command::Open(path.clone())
            } else {
                Command::Reveal(path.clone())
            });
        }
    }
    cmd
}

fn mb_text(bytes: u64, vi: bool) -> String {
    let text = format!("{:.1}", bytes as f64 / (1024. * 1024.));
    if vi {
        text.replace('.', ",")
    } else {
        text
    }
}

fn progress_text(done: u64, total: Option<u64>, vi: bool) -> String {
    match total {
        Some(total) if total > 0 => {
            let pct = ((done as f64 / total as f64) * 100.)
                .clamp(0., 100.)
                .round() as u32;
            format!(
                "{} / {} MB · {}%",
                mb_text(done, vi),
                mb_text(total, vi),
                pct
            )
        }
        _ => format!("{} MB", mb_text(done, vi)),
    }
}

fn ffmpeg_card(ui: &mut Ui, a: &mut State, card: Rect, p: &theme::Palette) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let idx = a.visible_notice_index()?;
    let (title, message, progress, failed, id) = {
        let n = &a.notices[idx];
        (
            n.title.clone(),
            n.message.clone(),
            n.progress,
            n.error,
            n.id,
        )
    };
    let mut command = None;
    let hint = if failed {
        use crate::core::ffmpeg::State;
        match crate::core::ffmpeg::state() {
            State::Failed {
                error:
                    crate::core::ffmpeg::Error::Archive | crate::core::ffmpeg::Error::Incompatible,
                ..
            } => Some(t.ffmpeg_archive_reinstall_hint.to_owned()),
            State::Failed {
                resume: Some(n), ..
            } if n >= crate::core::ffmpeg::SIZE => Some(t.ffmpeg_resume_cached.to_owned()),
            State::Failed {
                resume: Some(n), ..
            } => Some(format!(
                "{} {} {}",
                t.ffmpeg_resume_kept,
                mb_text(n, vi),
                t.ffmpeg_resume_action
            )),
            _ => Some(t.ffmpeg_retry_fresh.to_owned()),
        }
    } else {
        None
    };
    let close = Rect::from_center_size(pos2(card.right() - 22., card.top() + 17.), vec2(30., 30.));
    let close_btn = hit(ui, close, t.close, p);
    Icon::Close.paint_motion(
        ui,
        close_btn.id,
        close.center(),
        p.text,
        16.,
        close_btn.hovered(),
        close_btn.clicked(),
        0.,
        ui.style().animation_time <= 0.,
    );
    if close_btn.clicked() {
        a.notices.retain(|x| x.id != id);
        return None;
    }
    let left = card.left() + 16.;
    ui.painter().text(
        pos2(left, card.top() + 18.),
        Align2::LEFT_CENTER,
        &title,
        theme::strong(15.),
        p.text,
    );
    ui.painter().text(
        pos2(left, card.top() + 42.),
        Align2::LEFT_CENTER,
        &message,
        FontId::proportional(13.),
        p.muted,
    );
    let bar = Rect::from_min_max(
        pos2(left, card.top() + 58.),
        pos2(card.right() - 16., card.top() + 66.),
    );
    ui.painter().rect_filled(bar, 4, p.well);
    if let Some((done, total)) = progress {
        if let Some(total) = total.filter(|t| *t > 0) {
            let frac = (done as f32 / total as f32).clamp(0., 1.);
            let fill =
                Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * frac, bar.max.y));
            ui.painter().rect_filled(fill, 4, p.blue);
        }
        ui.painter().text(
            pos2(left, card.top() + 84.),
            Align2::LEFT_CENTER,
            progress_text(done, total, vi),
            FontId::proportional(12.5),
            p.text,
        );
    }
    if let Some(text) = hint {
        ui.painter().text(
            pos2(left, card.top() + 84.),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(12.5),
            p.text,
        );
    }
    ui.painter().text(
        pos2(left, card.top() + 106.),
        Align2::LEFT_CENTER,
        t.ffmpeg_prepare_photo,
        FontId::proportional(12.5),
        p.muted,
    );
    if failed {
        let r = Rect::from_min_max(
            pos2(card.right() - 108., card.top() + 94.),
            pos2(card.right() - 16., card.top() + 124.),
        );
        ui.painter().rect_filled(r, 14, p.tab_active);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            t.ffmpeg_retry,
            theme::strong(13.),
            p.blue,
        );
        if hit(ui, r, t.ffmpeg_retry, p).clicked() {
            command = Some(Command::RetryFfmpeg);
        }
    }
    command
}

fn bell_card(ui: &mut Ui, a: &mut State, lang: Language) -> Option<Command> {
    let t = lang.text();

    let p = theme::panels(ui);
    let list: Vec<(usize, String, NoticeKind)> = a
        .notices
        .iter()
        .enumerate()
        .filter(|(_, n)| n.collapsed)
        .map(|(i, n)| (i, n.title.clone(), n.kind))
        .collect();
    let card = ui.max_rect();
    ui.painter().text(
        pos2(card.left() + 16., card.top() + 17.),
        Align2::LEFT_CENTER,
        t.waiting_notices,
        theme::strong(15.),
        p.text,
    );
    for (row, (idx, title, kind)) in list.iter().enumerate() {
        let y = card.top() + 40. + row as f32 * 24.;
        let color = if kind.collapses() { p.warning } else { p.text };
        ui.painter().text(
            pos2(card.left() + 16., y),
            Align2::LEFT_CENTER,
            format!("{title}  ·  {}×", a.notices[*idx].count),
            FontId::proportional(13.),
            color,
        );
        let r = Rect::from_min_max(pos2(card.left(), y - 11.), pos2(card.right(), y + 11.));
        if hit(ui, r, t.open_notice, &p).clicked() {
            if let Some(n) = a.notices.get_mut(*idx) {
                n.collapsed = false;
                n.shown = std::time::Duration::ZERO;
                n.remaining = std::time::Duration::from_secs(a.prefs.seconds.into());
                n.created = Instant::now();
            }
        }
    }
    None
}

fn prompt_notice(lang: Language, to_tray: bool) -> Notice {
    let t = lang.text();
    Notice {
        id: u64::MAX,
        kind: NoticeKind::Decision,
        created: Instant::now(),
        remaining: std::time::Duration::from_secs(5),
        total: std::time::Duration::from_secs(5),
        shown: std::time::Duration::ZERO,
        count: 1,
        collapsed: false,
        rows: Vec::new(),
        title: if to_tray {
            t.stop_save_hide
        } else {
            t.stop_save_quit
        }
        .into(),
        message: t.back_to_recording.into(),
        error: true,
        path: None,
        image: None,
        retry: None,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
        copy_failed: false,
    }
}

fn preview_texture(ui: &mut Ui, img: &Arc<image::RgbaImage>) -> TextureHandle {
    let key = Id::new("photo-preview");
    let id = Arc::as_ptr(img) as usize;
    let cached = ui.data(|d| d.get_temp::<(usize, TextureHandle)>(key));
    if let Some((_, tex)) = cached.filter(|(old, _)| *old == id) {
        return tex;
    }
    let factor = (96. / img.width().max(1) as f32).min(64. / img.height().max(1) as f32);
    let sm = image::imageops::thumbnail(
        img.as_ref(),
        (img.width() as f32 * factor).max(1.) as u32,
        (img.height() as f32 * factor).max(1.) as u32,
    );
    let tex = ui.ctx().load_texture(
        "photo-preview",
        ColorImage::from_rgba_unmultiplied(
            [sm.width() as usize, sm.height() as usize],
            sm.as_raw(),
        ),
        TextureOptions::LINEAR,
    );
    ui.data_mut(|d| d.insert_temp(key, (id, tex.clone())));
    tex
}

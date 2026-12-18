use super::*;

pub(crate) fn notice_card(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let card = ui.max_rect();
    let tr = |vi: &'static str, en: &'static str| a.prefs.tr(vi, en);
    let p = theme::palette(ui.visuals().dark_mode);
    let quit = a.confirm_open();
    let to_tray = a.panel == Panel::StopAndHide;
    let t = if !quit && a.prefs.effects.toast && !a.prefs.reduce_motion {
        a.notice_at
            .map_or(1., |at| (at.elapsed().as_secs_f32() / 0.25).min(1.))
    } else {
        1.
    };
    if t < 1. {
        ui.ctx().request_repaint();
    }
    let mut prompt = Notice {
        rows: Vec::new(),
        title: if to_tray {
            tr(
                "Dừng quay và lưu trước khi ẩn?",
                "Stop and save before hiding?",
            )
        } else {
            tr(
                "Dừng quay và lưu trước khi thoát?",
                "Stop and save before quitting?",
            )
        }
        .into(),
        message: tr(
            "Quay lại để tiếp tục ghi hình.",
            "Go back to continue recording.",
        )
        .into(),
        error: true,
        path: None,
        image: None,
        until: Instant::now(),
        retry: None,
        save_failed: false,
        copy_failed: false,
    };
    let n = if quit {
        &mut prompt
    } else {
        a.notices.last_mut()?
    };
    if !n.rows.is_empty() && !quit {
        let title = n.title.clone();
        let rows = n.rows.clone();
        return notice_rows(ui, a, card, &p, &title, &rows);
    }
    if ui.rect_contains_pointer(card) {
        n.until = Instant::now() + std::time::Duration::from_secs(a.prefs.seconds.into());
    }
    let y = card.center().y;
    let close = Rect::from_center_size(pos2(card.right() - 24., y), vec2(32., 32.));
    Icon::Close.paint(ui, close.center(), p.text, 17.);
    if hit(ui, close, tr("Đóng", "Close"), &p).clicked() {
        if quit {
            a.panel = Panel::None;
        } else {
            if matches!(n.retry, Some((Mode::Video, _))) {
                a.failed_video = None;
            }
            a.notices.pop();
        }
        return None;
    }
    let (icon, color) = if n.error {
        (Icon::Warning, p.warning)
    } else {
        (Icon::Check, p.blue)
    };
    let shake = if n.error && t < 0.64 {
        (t * std::f32::consts::TAU / 0.64).sin() * 3.
    } else {
        0.
    };
    let preview = n.image.as_ref().filter(|_| a.prefs.preview);
    if let Some(img) = preview {
        let key = Id::new("photo-preview");
        let id = Arc::as_ptr(img) as usize;
        let cached = ui.data(|d| d.get_temp::<(usize, TextureHandle)>(key));
        let tex = if let Some((_, tex)) = cached.filter(|(old, _)| *old == id) {
            tex
        } else {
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
        };
        let target = Rect::from_center_size(
            pos2(card.left() + 36., y),
            tex.size_vec2() * 0.5 * (0.9 + t * 0.1),
        );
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
    icon.paint(
        ui,
        center + vec2(shake, 0.),
        color,
        if n.error { 20. } else { 14. + 6. * t },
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
    } else if let Some((mode, _)) = n.retry {
        if mode == Mode::Photo && !a.processing && a.countdown.is_none() {
            action(tr("Chọn lại", "Reselect"), Command::Reset);
        }
    } else if n.error && n.image.is_some() {
        if let Some(img) = &n.image {
            let manual = !n.copy_failed && !n.save_failed;
            if n.copy_failed || manual {
                action(
                    if manual {
                        tr("Sao chép", "Copy")
                    } else {
                        tr("Sao chép lại", "Retry copy")
                    },
                    Command::CopyImage(img.clone()),
                );
            }
            if n.save_failed || manual {
                action(
                    if manual {
                        tr("Lưu ảnh", "Save")
                    } else {
                        tr("Lưu lại", "Save as")
                    },
                    Command::SaveAs(img.clone()),
                );
            }
        }
    } else if let Some(path) = &n.path {
        let title = if path.extension().is_some_and(|e| e == "mp4") {
            tr("Mở video", "Open video")
        } else {
            tr("Mở ảnh", "Open image")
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
        a.mode = Mode::Photo;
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
    let tr = |v: &'static str, e: &'static str| a.prefs.tr(v, e);
    let mut cmd = None;
    let close = Rect::from_center_size(pos2(card.right() - 22., card.top() + 17.), vec2(30., 30.));
    Icon::Close.paint(ui, close.center(), p.text, 16.);
    if hit(ui, close, tr("Đóng", "Close"), p).clicked() {
        a.notices.pop();
        return None;
    }
    ui.painter().text(
        pos2(card.left() + 16., card.top() + 17.),
        Align2::LEFT_CENTER,
        title,
        theme::strong(15.),
        p.text,
    );
    for (i, row) in rows.iter().enumerate() {
        let y = card.top() + 40. + i as f32 * 26.;
        let color = if row.error.is_some() {
            p.danger
        } else {
            p.text
        };
        let actions = if row.path.is_some() {
            130.
        } else if row.retry.is_some() {
            76.
        } else {
            16.
        };
        let clip = Rect::from_min_max(
            pos2(card.left() + 16., y - 12.),
            pos2(card.right() - actions - 8., y + 12.),
        );
        let label = match &row.error {
            Some(e) => format!("{} · {e}", row.label),
            None => row.label.clone(),
        };
        ui.painter().with_clip_rect(clip).text(
            pos2(card.left() + 16., y),
            Align2::LEFT_CENTER,
            &label,
            FontId::proportional(12.5),
            color,
        );
        if let Some(err) = &row.error {
            ui.interact(clip, Id::new(("row.tip", i)), Sense::hover())
                .on_hover_text(err);
        }
        if let Some(session) = &row.retry {
            let r = Rect::from_center_size(pos2(card.right() - 44., y), vec2(64., 22.));
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                tr("Thử lại", "Retry"),
                theme::strong(12.),
                p.blue,
            );
            if hit(ui, r, tr("Thử lại", "Retry"), p).clicked() {
                cmd = Some(Command::RetryDeferred(session.clone()));
            }
        }
        if let Some(path) = &row.path {
            for (dx, label, command) in [
                (118., tr("Chép", "Copy"), Command::CopyPath(path.clone())),
                (76., tr("Vị trí", "Reveal"), Command::Reveal(path.clone())),
                (32., tr("Mở", "Open"), Command::Open(path.clone())),
            ] {
                let r = Rect::from_center_size(pos2(card.right() - dx, y), vec2(40., 22.));
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    theme::strong(12.),
                    p.blue,
                );
                if hit(ui, r, label, p).clicked() {
                    cmd = Some(command);
                }
            }
        }
    }
    cmd
}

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
    if !quit
        && !pending_image
        && icon_button(ui, Icon::Minus, collapse, txt.notice_minimize, &p, 14.).clicked()
    {
        n.collapsed = true;
        n.shown = std::time::Duration::ZERO;
        return None;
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
        ui.painter()
            .rect_filled(r, theme::BUTTON_RADIUS, p.tab_active);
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

/// Shortens `text` in the middle with an ellipsis so the head and the file
/// extension stay visible within `max_w` pixels.
pub(crate) fn fit_middle(ui: &Ui, text: &str, max_w: f32, font: FontId) -> String {
    let color = ui.visuals().text_color();
    let fits = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), color)
            .size()
            .x
            <= max_w
    };
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let build = |keep: usize| -> String {
        if keep == 0 {
            return "…".to_owned();
        }
        let head = keep.div_ceil(2);
        let tail = keep - head;
        let mut out: String = chars[..head].iter().collect();
        out.push('…');
        if tail > 0 {
            out.extend(chars[chars.len() - tail..].iter());
        }
        out
    };
    let mut lo = 0usize;
    let mut hi = chars.len().saturating_sub(1);
    let mut best = "…".to_owned();
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let candidate = build(mid);
        if fits(&candidate) {
            best = candidate;
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    best
}

/// Bề rộng phần bên phải của một hàng kết quả trong thẻ nhiều tệp: nhãn trạng
/// thái, hai liên kết Mở/Mở thư mục, nút menu và các khoảng cách giữa chúng.
/// Chừa thêm biên an toàn để nút không bị cắt qua mép thẻ (spec/11, mục 4).
pub(crate) fn row_right_width(
    has_path: bool,
    status_w: f32,
    open_w: f32,
    files_w: f32,
    menu_size: f32,
    button_pad_x: f32,
    spacing_x: f32,
) -> f32 {
    if !has_path {
        return status_w;
    }
    let menu_w = menu_size + 2. * button_pad_x;
    status_w + open_w + files_w + menu_w + 4. * spacing_x + 8.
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

include!("notice_notice_rows_1.rsinc");

include!("notice_ffmpeg_card_1.rsinc");

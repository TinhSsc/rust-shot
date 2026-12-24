use super::*;
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Clone)]
struct FileMeta {
    exists: bool,
    len: u64,
    date: String,
}

#[derive(Clone)]
enum MetaState {
    Loading,
    Done(FileMeta),
}

#[derive(Clone)]
enum ThumbState {
    Loading,
    Ready(TextureHandle),
    Failed,
}

static META_LOADING: AtomicUsize = AtomicUsize::new(0);
static THUMB_LOADING: AtomicUsize = AtomicUsize::new(0);

fn meta_id(path: &std::path::Path) -> Id {
    Id::new(("history-meta", path))
}
fn thumb_id(path: &std::path::Path) -> Id {
    Id::new(("history-thumb", path))
}
fn paint_fallback(ui: &Ui, rect: Rect, video: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = theme::panels(ui);
    let hovered = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|pt| rect.contains(pt));
    (if video { Icon::Video } else { Icon::Camera }).paint_motion(
        ui,
        Id::new((
            "history.fallback.icon",
            rect.left().to_bits(),
            rect.top().to_bits(),
        )),
        rect.center(),
        p.muted,
        20.,
        hovered,
        false,
        0.,
        ui.style().animation_time <= 0.,
    );
}

pub(super) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let mut cmd = None;

    ui.horizontal_wrapped(|ui| {
        for (i, name) in [t.pictures, t.videos].into_iter().enumerate() {
            if ui.button(name).clicked() {
                cmd = Some(Command::Open(a.prefs.directories[i].clone()))
            }
        }
        if let Some(path) = a.last_saved.as_ref().or_else(|| a.history.first()) {
            if ui.button(t.reveal).clicked() {
                cmd = Some(Command::Reveal(path.clone()))
            }
        }
    });
    if !a.sessions.is_empty() {
        ui.separator();
        ui.label(RichText::new(crate::i18n::text(vi).export_sessions).font(theme::strong(14.)));
        for session in &a.sessions {
            ui.horizontal_wrapped(|ui| {
                let count = session.files.iter().filter(|f| f.ok).count();
                ui.label(
                    RichText::new(format!(
                        "{} · {}/{}",
                        session.at,
                        count,
                        session.files.len()
                    ))
                    .size(12.)
                    .color(theme::panels(ui).muted),
                );
                for file in &session.files {
                    if file.ok {
                        if ui.small_button(&file.name).clicked() {
                            cmd = Some(Command::Open(file.path.clone()));
                        }
                    } else {
                        ui.label(
                            RichText::new(&file.name)
                                .size(11.)
                                .color(theme::panels(ui).danger),
                        );
                    }
                }
                if count < session.files.len()
                    && ui.small_button(crate::i18n::text(vi).retry_2).clicked()
                {
                    cmd = Some(Command::RetryDeferred(session.id.clone()));
                }
            });
        }
    }
    ui.horizontal(|ui| {
        for (i, name) in [crate::i18n::text(vi).recent, t.photo, t.video]
            .into_iter()
            .enumerate()
        {
            ui.selectable_value(&mut a.filter, i, name);
        }
        if !a.history.is_empty() {
            if a.confirm_clear {
                if ui
                    .button(crate::i18n::text(vi).confirm_clear_history)
                    .clicked()
                {
                    cmd = Some(Command::ClearHistory);
                }
                if ui.button(t.back).clicked() {
                    a.confirm_clear = false;
                }
            } else if ui
                .button(crate::i18n::text(vi).clear_history_list)
                .clicked()
            {
                a.confirm_clear = true;
            }
        }
    });

    let current: HashSet<PathBuf> = a.history.iter().cloned().collect();
    let seen_id = Id::new("history-seen");
    let seen = ui
        .data(|d| d.get_temp::<HashSet<PathBuf>>(seen_id))
        .unwrap_or_default();
    if seen != current {
        let ctx = ui.ctx().clone();
        for path in seen.difference(&current) {
            ctx.data_mut(|d| {
                d.remove::<MetaState>(meta_id(path));
                d.remove::<ThumbState>(thumb_id(path));
            });
        }
        ui.data_mut(|d| d.insert_temp(seen_id, current));
    }

    for idx in 0..a.history.len() {
        let path = a.history[idx].clone();
        let video = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("mp4"));
        if a.filter != 0 && a.filter != 1 + video as usize {
            continue;
        }
        ui.separator();

        let mid = meta_id(&path);
        if ui.data(|d| d.get_temp::<MetaState>(mid)).is_none()
            && META_LOADING.load(Ordering::Acquire) < 4
        {
            META_LOADING.fetch_add(1, Ordering::AcqRel);
            ui.data_mut(|d| d.insert_temp(mid, MetaState::Loading));
            let ctx = ui.ctx().clone();
            let owned = path.clone();
            std::thread::spawn(move || {
                let meta = match std::fs::metadata(&owned) {
                    Ok(m) => FileMeta {
                        exists: true,
                        len: m.len(),
                        date: m
                            .modified()
                            .ok()
                            .map(chrono::DateTime::<chrono::Local>::from)
                            .map(|d| d.format("%d/%m %H:%M").to_string())
                            .unwrap_or_default(),
                    },
                    Err(_) => FileMeta {
                        exists: false,
                        len: 0,
                        date: String::new(),
                    },
                };
                META_LOADING.fetch_sub(1, Ordering::AcqRel);
                ctx.data_mut(|d| d.insert_temp(mid, MetaState::Done(meta)));
                ctx.request_repaint();
            });
        }
        let state = ui.data(|d| d.get_temp::<MetaState>(mid));
        let meta = match &state {
            Some(MetaState::Done(m)) => Some(m.clone()),
            _ => None,
        };
        let exists = meta.as_ref().is_some_and(|m| m.exists);

        ui.horizontal(|ui| {
            if exists {
                file_thumb(ui, &path, video);
            } else {
                let (_, rect) = ui.allocate_space(vec2(64., 36.));
                if meta.is_some() {
                    paint_fallback(ui, rect, video);
                }
            }
            ui.vertical(|ui| {
                ui.label(path.file_name().unwrap_or_default().to_string_lossy());
                if let Some(m) = &meta {
                    if m.exists {
                        ui.small(format!("{} · {:.1} KB", m.date, m.len as f64 / 1024.));
                    } else {
                        ui.label(crate::i18n::text(vi).missing_2);
                    }
                }
            });
        });
        if let Some(c) = item_action_buttons(ui, a, &path, video, exists, vi) {
            cmd = Some(c);
        }
    }
    cmd
}

fn file_thumb(ui: &mut Ui, path: &std::path::Path, video: bool) {
    let id = thumb_id(path);
    if let Some(state) = ui.data(|d| d.get_temp::<ThumbState>(id)) {
        match state {
            ThumbState::Ready(tex) => {
                ui.image((tex.id(), vec2(64., 36.)));
            }
            ThumbState::Loading | ThumbState::Failed => {
                let (_, rect) = ui.allocate_space(vec2(64., 36.));
                paint_fallback(ui, rect, video);
            }
        }
        return;
    }
    let (_, rect) = ui.allocate_space(vec2(64., 36.));
    if !ui.is_rect_visible(rect) {
        return;
    }
    paint_fallback(ui, rect, video);
    if THUMB_LOADING.load(Ordering::Acquire) >= 2 {
        return;
    }
    THUMB_LOADING.fetch_add(1, Ordering::AcqRel);
    ui.data_mut(|d| d.insert_temp(id, ThumbState::Loading));
    let ctx = ui.ctx().clone();
    let owned = path.to_owned();
    std::thread::spawn(move || {
        let img = if video {
            crate::core::ffmpeg::acquire(std::time::Duration::from_secs(5))
                .and_then(|guard| {
                    guard
                        .command()
                        .args(["-v", "error", "-i"])
                        .arg(&owned)
                        .args([
                            "-frames:v",
                            "1",
                            "-s",
                            "96x54",
                            "-f",
                            "image2pipe",
                            "-vcodec",
                            "png",
                            "-",
                        ])
                        .output()
                        .ok()
                })
                .and_then(|o| image::load_from_memory(&o.stdout).ok())
        } else {
            image::open(&owned).ok()
        };
        let result = img.map(|i| {
            let small = image::imageops::thumbnail(&i, 96, 54);
            ctx.load_texture(
                format!("history-{}", owned.display()),
                ColorImage::from_rgba_unmultiplied([96, 54], &small),
                TextureOptions::LINEAR,
            )
        });
        THUMB_LOADING.fetch_sub(1, Ordering::AcqRel);
        let state = match result {
            Some(tex) => ThumbState::Ready(tex),
            None => ThumbState::Failed,
        };
        ctx.data_mut(|d| d.insert_temp(id, state));
        ctx.request_repaint();
    });
}

fn item_action_buttons(
    ui: &mut Ui,
    a: &mut State,
    path: &std::path::PathBuf,
    video: bool,
    exists: bool,
    vi: bool,
) -> Option<Command> {
    let back = if vi {
        Language::Vi.text().back
    } else {
        Language::En.text().back
    };
    let mut cmd = None;

    if exists {
        if ui.button(crate::i18n::text(vi).open_2).clicked() {
            cmd = Some(Command::Open(path.clone()))
        }
        if ui.button(crate::i18n::text(vi).show_in_folder).clicked() {
            cmd = Some(Command::Reveal(path.clone()))
        }
        if ui
            .button(if video {
                crate::i18n::text(vi).copy_path_2
            } else {
                crate::i18n::text(vi).copy_image
            })
            .clicked()
        {
            cmd = Some(Command::Copy(path.clone()))
        }
    }
    if ui
        .button(crate::i18n::text(vi).remove_from_history)
        .clicked()
    {
        cmd = Some(Command::Forget(path.clone()));
    }
    if a.permanent.as_ref() == Some(path) {
        ui.label(
            RichText::new(crate::i18n::text(vi).could_not_move_to_recycle_bin)
                .color(theme::panels(ui).danger)
                .size(12.),
        );
        if ui
            .button(crate::i18n::text(vi).delete_permanently)
            .clicked()
        {
            cmd = Some(Command::Permanent(path.clone()));
        }
        if ui.button(crate::i18n::text(vi).cancel_2).clicked() {
            a.permanent = None;
        }
    } else if a.confirm.as_ref() == Some(path) {
        if ui.button(crate::i18n::text(vi).confirm_delete).clicked() {
            cmd = Some(Command::Remove(path.clone()))
        }
        if ui.button(back).clicked() {
            a.confirm = None;
        }
    } else if ui
        .button(if exists {
            crate::i18n::text(vi).delete
        } else {
            crate::i18n::text(vi).forget
        })
        .clicked()
    {
        if exists {
            a.confirm = Some(path.clone());
        } else {
            cmd = Some(Command::Forget(path.clone()));
        }
    }

    cmd
}

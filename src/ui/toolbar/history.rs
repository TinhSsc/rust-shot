use super::*;
pub(super) fn show(ui: &mut Ui, a: &mut State) -> Option<Command> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut cmd = None;

    ui.horizontal_wrapped(|ui| {
        for (i, name) in [t.pictures, t.videos].into_iter().enumerate() {
            if ui.button(name).clicked() {
                cmd = Some(Command::Open(a.prefs.directories[i].clone()))
            }
        }
        if let Some(path) = a.history.first() {
            if ui.button(t.reveal).clicked() {
                cmd = Some(Command::Reveal(path.clone()))
            }
        }
    });
    if !a.sessions.is_empty() {
        ui.separator();
        ui.label(RichText::new(tr("Phiên xuất", "Export sessions")).font(theme::strong(14.)));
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
                if count < session.files.len() && ui.small_button(tr("Thử lại", "Retry")).clicked()
                {
                    cmd = Some(Command::RetryDeferred(session.id.clone()));
                }
            });
        }
    }
    ui.horizontal(|ui| {
        for (i, name) in [tr("Gần đây", "Recent"), t.photo, t.video]
            .into_iter()
            .enumerate()
        {
            ui.selectable_value(&mut a.filter, i, name);
        }
        if !a.history.is_empty() {
            if a.confirm_clear {
                if ui
                    .button(tr("Xác nhận xóa lịch sử", "Confirm clear history"))
                    .clicked()
                {
                    cmd = Some(Command::ClearHistory);
                }
                if ui.button(t.back).clicked() {
                    a.confirm_clear = false;
                }
            } else if ui
                .button(tr("Xóa danh sách lịch sử", "Clear history list"))
                .clicked()
            {
                a.confirm_clear = true;
            }
        }
    });
    for path in a.history.clone() {
        let video = path.extension().is_some_and(|s| s == "mp4");
        if a.filter != 0 && a.filter != 1 + video as usize {
            continue;
        }
        ui.separator();
        let info = path.metadata();
        ui.horizontal(|ui| {
            if info.is_ok() {
                file_thumb(ui, &path, video);
            }
            ui.vertical(|ui| {
                ui.label(path.file_name().unwrap_or_default().to_string_lossy());
                if let Ok(m) = &info {
                    let date = m
                        .modified()
                        .map(chrono::DateTime::<chrono::Local>::from)
                        .unwrap_or_default();
                    ui.small(format!(
                        "{} · {:.1} KB",
                        date.format("%d/%m %H:%M"),
                        m.len() as f64 / 1024.
                    ));
                } else {
                    ui.label(tr("Không tìm thấy", "Missing"));
                }
            });
        });
        if let Some(c) = item_action_buttons(ui, a, &path, video, info.is_ok(), vi) {
            cmd = Some(c);
        }
    }
    cmd
}
fn file_thumb(ui: &mut Ui, path: &std::path::Path, video: bool) {
    use std::os::windows::process::CommandExt;
    let id = Id::new(path);
    if let Some(tex) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
        ui.image((tex.id(), vec2(64., 36.)));
        return;
    }
    let (_, rect) = ui.allocate_space(vec2(64., 36.));
    if !ui.is_rect_visible(rect) {
        return;
    }
    if ui.data(|d| d.get_temp::<bool>(id)).is_some() {
        return;
    }
    ui.data_mut(|d| d.insert_temp(id, true));
    let ctx = ui.ctx().clone();
    let path = path.to_owned();
    static LOADING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    use std::sync::atomic::Ordering;
    if LOADING.fetch_add(1, Ordering::AcqRel) >= 2 {
        LOADING.fetch_sub(1, Ordering::AcqRel);
        ui.data_mut(|d| d.remove::<bool>(id));
        return;
    }
    std::thread::spawn(move || {
        let img = if video {
            std::process::Command::new("ffmpeg.exe")
                .creation_flags(0x08000000)
                .args(["-v", "error", "-i"])
                .arg(path)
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
                .and_then(|o| image::load_from_memory(&o.stdout).ok())
        } else {
            image::open(path).ok()
        };
        LOADING.fetch_sub(1, Ordering::AcqRel);
        ctx.request_repaint();
        if let Some(img) = img {
            let small = img
                .resize_to_fill(96, 54, image::imageops::FilterType::Triangle)
                .to_rgba8();
            let tex = ctx.load_texture(
                "history",
                ColorImage::from_rgba_unmultiplied([96, 54], &small),
                TextureOptions::LINEAR,
            );
            ctx.data_mut(|d| d.insert_temp(id, tex));
            ctx.request_repaint();
        }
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
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let back = if vi {
        Language::Vi.text().back
    } else {
        Language::En.text().back
    };
    let mut cmd = None;

    if exists {
        if ui.button(tr("Mở", "Open")).clicked() {
            cmd = Some(Command::Open(path.clone()))
        }
        if ui.button(tr("Vị trí tệp", "Show in folder")).clicked() {
            cmd = Some(Command::Reveal(path.clone()))
        }
        if ui
            .button(if video {
                tr("Chép đường dẫn", "Copy path")
            } else {
                tr("Sao chép ảnh", "Copy image")
            })
            .clicked()
        {
            cmd = Some(Command::Copy(path.clone()))
        }
    }
    if ui
        .button(tr("Bỏ khỏi lịch sử", "Remove from history"))
        .clicked()
    {
        cmd = Some(Command::Forget(path.clone()));
    }
    if a.permanent.as_ref() == Some(path) {
        ui.label(
            RichText::new(tr(
                "Không thể chuyển vào Thùng rác.",
                "Could not move to Recycle Bin.",
            ))
            .color(theme::panels(ui).danger)
            .size(12.),
        );
        if ui
            .button(tr("Xóa vĩnh viễn", "Delete permanently"))
            .clicked()
        {
            cmd = Some(Command::Permanent(path.clone()));
        }
        if ui.button(tr("Hủy", "Cancel")).clicked() {
            a.permanent = None;
        }
    } else if a.confirm.as_ref() == Some(path) {
        if ui.button(tr("Xác nhận xóa", "Confirm delete")).clicked() {
            cmd = Some(Command::Remove(path.clone()))
        }
        if ui.button(back).clicked() {
            a.confirm = None;
        }
    } else if ui
        .button(if exists {
            tr("Xóa", "Delete")
        } else {
            tr("Bỏ mục", "Forget")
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

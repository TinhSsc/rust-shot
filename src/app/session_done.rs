use super::*;
use crate::features::recording::BranchState;
impl App {
    pub(super) fn photo_done(&mut self, id: u64, out: Result<capture::Output, String>) {
        let Some(area) = self.jobs.photos.remove(&id) else {
            return;
        };
        let out = match out {
            Ok(o) => o,
            Err(e) => {
                self.error(e);
                let title = self
                    .bar
                    .prefs
                    .tr("Chưa chụp được ảnh", "Unable to capture")
                    .into();
                let n = self.bar.notices.last_mut().unwrap();
                n.title = title;
                n.retry = Some((Mode::Photo, area));
                return;
            }
        };
        let t = self.bar.prefs.lang.text();
        let mut text = String::new();
        let mut error = false;
        let mut kind = None;
        let save_failed = matches!(&out.saved, Some(Err(_)));
        let copy_failed = matches!(&out.copied, Some(Err(_)));
        let path = match out.saved {
            Some(Ok(path)) => {
                self.remember(&path);
                kind = Some(
                    path.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_uppercase(),
                );
                Some(path)
            }
            Some(Err(e)) => {
                error = true;
                text = format!("{} · {e}", t.save_fail);
                None
            }
            None => None,
        };
        let saved_ok = path.is_some();
        let mut copied_ok = false;
        match out.copied {
            Some(Ok(())) => {
                copied_ok = true;
                if error {
                    text += &format!(" · {}", t.notice_copied);
                }
            }
            Some(Err(e)) => {
                error = true;
                if !text.is_empty() {
                    text += " · ";
                }
                text += &format!("{} · {e}", t.uncopied);
            }
            None => {}
        }
        if !error && !saved_ok && !copied_ok {
            error = true;
            text = t.notice_unsaved.into();
        }
        if !error {
            let ext = kind.unwrap_or_else(|| self.bar.prefs.format.to_uppercase());
            text = format!("{}  •  {} × {}", ext, area.w, area.h);
        }
        let manual = !saved_ok && !copied_ok && !save_failed && !copy_failed;
        let title = if manual {
            self.bar
                .prefs
                .tr("Đã chụp · Chưa lưu", "Captured · Not saved")
        } else if saved_ok && copied_ok {
            self.bar.prefs.tr("Đã lưu và sao chép", "Saved and copied")
        } else if saved_ok && copy_failed {
            self.bar
                .prefs
                .tr("Ảnh đã lưu, chưa sao chép được", "Saved, copy failed")
        } else if copied_ok && save_failed {
            self.bar
                .prefs
                .tr("Đã sao chép, chưa lưu được ảnh", "Copied, save failed")
        } else if error {
            t.notice_photo_fail
        } else if copied_ok {
            t.notice_copied
        } else {
            t.notice_photo
        };
        self.notice(title.into(), text, error, path, Some(out.image));
        if error {
            let notice = self.bar.notices.last_mut().unwrap();
            notice.save_failed = save_failed;
            notice.copy_failed = copy_failed;
        }
        self.hidden = self.tray_hidden && !error;
    }
    pub(super) fn session_done(&mut self, id: u64, out: recording::SessionOutcome) {
        if self.jobs.video.as_ref().is_none_or(|v| v.id != id) {
            return;
        }
        let v = self.jobs.video.take().unwrap();
        let elapsed = v.control.snapshot().elapsed;
        self.bar.folded = false;
        self.bar.idle_since = None;
        if !self.bar.selecting {
            self.bar.mode = Mode::Video;
            let partial = out.saved() != out.outputs.len();
            self.bar.selection = (self.bar.prefs.remember_area || partial).then_some(v.area);
        }
        if self.bar.confirm_open() {
            self.bar.panel = Panel::None;
        }
        self.hidden = self.tray_hidden && out.saved() == out.outputs.len();
        let mut saved_paths = Vec::new();
        for output in &out.outputs {
            if output.state == BranchState::Saved {
                self.remember(&output.path);
                saved_paths.push(output.path.clone());
            }
        }
        self.remember_session(&out);
        if out.saved() > 0 {
            self.feedback.saved = Some((v.area, Instant::now()));
            let names: Vec<String> = saved_paths
                .iter()
                .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .collect();
            let title = if out.saved() == out.outputs.len() {
                self.bar.prefs.tr("Đã lưu video", "Videos saved").to_owned()
            } else {
                format!(
                    "{} {}/{}",
                    self.bar.prefs.tr("Đã lưu", "Saved"),
                    out.saved(),
                    out.outputs.len()
                )
            };
            let mut message = format!(
                "{:02}:{:02}",
                elapsed.as_secs() / 60,
                elapsed.as_secs() % 60
            );
            for name in names {
                message.push_str(" · ");
                message.push_str(&name);
            }
            if let Some(src) = &out.source {
                message.push_str(&format!(
                    " · {} · {}s",
                    src.display(),
                    out.elapsed_ms / 1000
                ));
            }
            let deferred = v
                .plan
                .as_ref()
                .is_some_and(|p| p.mode == crate::features::export::RunMode::Deferred);
            let retry = (deferred && out.source.is_some()).then(|| out.session_id.clone());
            let partial = out.saved() != out.outputs.len();
            self.notice(title, message, partial, saved_paths.first().cloned(), None);
            let rows = self.output_rows(&out.outputs, retry.as_deref());
            if let Some(notice) = self.bar.notices.last_mut() {
                notice.rows = rows;
            }
        } else {
            self.quitting = false;
            let error = out
                .outputs
                .iter()
                .find_map(|o| o.error.clone())
                .unwrap_or_else(|| self.bar.prefs.lang.text().capture_fail.to_owned());
            self.error(format!("{error} · {}", v.path.display()));
            if !elapsed.is_zero() {
                self.bar.source = Some(v.area);
            }
        }
    }
    pub(super) fn output_rows(
        &self,
        outputs: &[recording::OutputResult],
        retry: Option<&str>,
    ) -> Vec<toolbar::NoticeRow> {
        let vi = self.bar.prefs.lang == crate::i18n::Language::Vi;
        outputs
            .iter()
            .enumerate()
            .map(|(index, o)| {
                let letter = (b'A' + index as u8) as char;
                let name = o
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| o.output_id.clone());
                let label = format!("{letter} · {name}");
                if o.state == BranchState::Saved {
                    toolbar::NoticeRow {
                        label,
                        path: Some(o.path.clone()),
                        error: None,
                        retry: None,
                    }
                } else {
                    toolbar::NoticeRow {
                        label,
                        path: None,
                        error: Some(o.error.clone().unwrap_or_else(|| {
                            if vi {
                                "lỗi không rõ".into()
                            } else {
                                "unknown error".into()
                            }
                        })),
                        retry: retry.filter(|_| o.recoverable).map(str::to_owned),
                    }
                }
            })
            .collect()
    }
    pub(super) fn video_done(&mut self, id: u64, result: Result<String, String>) {
        if self.jobs.video.as_ref().is_none_or(|v| v.id != id) {
            return;
        }
        if self.jobs.video.as_ref().is_some_and(|v| v.control.ready())
            && self.feedback.recording.is_none_or(|s| s.0 != id || !s.2)
        {
            self.cue(Cue::Stop);
        }
        let v = self.jobs.video.take().unwrap();
        let elapsed = v.control.snapshot().elapsed;
        self.bar.folded = false;
        self.hidden = self.tray_hidden && result.is_ok();
        self.bar.idle_since = None;
        if !self.bar.selecting {
            self.bar.mode = Mode::Video;
            self.bar.selection =
                (self.bar.prefs.remember_area || result.is_err()).then_some(v.area);
        }
        if self.bar.confirm_open() {
            self.bar.panel = Panel::None;
        }
        match result {
            Ok(_) => {
                self.feedback.saved = Some((v.area, Instant::now()));
                self.remember(&v.path);
                self.notice(
                    self.bar.prefs.tr("Đã lưu video", "Video saved").into(),
                    format!(
                        "MP4  •  {:02}:{:02}  •  {} × {}",
                        elapsed.as_secs() / 60,
                        elapsed.as_secs() % 60,
                        v.area.w & !1,
                        v.area.h & !1
                    ),
                    false,
                    Some(v.path),
                    None,
                );
            }
            Err(e) => {
                self.quitting = false;
                self.error(format!("{e} · {}", v.path.display()));
                if !elapsed.is_zero() {
                    self.bar.source = Some(v.area);
                    self.bar.failed_video = Some(v.path);
                    let n = self.bar.notices.last_mut().unwrap();
                    n.title = self
                        .bar
                        .prefs
                        .tr("Lỗi lưu video", "Video save failed")
                        .into();
                    n.retry = Some((Mode::Video, v.area));
                }
            }
        }
    }
}

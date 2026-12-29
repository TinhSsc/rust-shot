use super::*;
use crate::features::recording::BranchState;
impl App {
    pub(super) fn photo_done(&mut self, id: u64, out: Result<capture::Output, String>) {
        let Some(area) = self.jobs.photos.remove(&id) else {
            return;
        };
        self.jobs.photo_windows.remove(&id);
        let out = match out {
            Ok(o) => o,
            Err(e) => {
                self.error(e);
                let title = self.bar.prefs.lang.text().unable_to_capture.into();
                if let Some(n) = self.bar.visible_notice_mut() {
                    n.title = title;
                    n.kind = crate::ui::toolbar::NoticeKind::Pending;
                    n.retry = Some((Mode::Photo, area));
                }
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
        let title = self.photo_title(manual, saved_ok, copied_ok, copy_failed, save_failed, error);
        self.notice(title.into(), text, error, path, Some(out.image));
        self.finish_photo_notice(error, manual, save_failed, copy_failed);
        let hide_after =
            (self.tray_hidden || self.temp_open) && !error && self.jobs.pending.is_none();
        if hide_after {
            self.temp_open = false;
            self.hidden = true;
        } else if !error {
            self.temp_open = false;
            self.hidden = false;
        }
    }
    pub(super) fn session_done(&mut self, id: u64, out: recording::SessionOutcome) {
        if self.jobs.video.as_ref().is_none_or(|v| v.id != id) {
            return;
        }
        let v = self.jobs.video.take().unwrap();
        self.bar.session_mic = None;
        self.bar.session_system = None;
        let elapsed = v.control.snapshot().elapsed;
        self.bar.folded = false;
        self.bar.idle_since = None;
        if !self.bar.selecting {
            self.bar.set_mode(Mode::Video);
            let partial = out.saved() != out.outputs.len();
            let keep = partial || out.interrupted;
            self.bar.selection = keep_video_selection(v.area, keep);
        }
        if self.bar.confirm_open() {
            self.bar.panel = Panel::None;
        }
        let audio_failed = out
            .outputs
            .iter()
            .any(|o| o.state == BranchState::Saved && o.error.is_some());
        let full_success = out.all_saved() && !out.interrupted && !audio_failed;
        self.hidden = (self.tray_hidden || self.temp_open) && full_success;
        if full_success {
            self.temp_open = false;
        }
        let mut saved_paths = Vec::new();
        for output in &out.outputs {
            if output.state == BranchState::Saved {
                self.remember(&output.path);
                saved_paths.push(output.path.clone());
            }
        }
        self.remember_session(&out);
        if out.saved() > 0 || out.outputs.iter().any(|o| o.recoverable) {
            if full_success {
                self.feedback.saved = Some((v.area, Instant::now()));
            } else {
                self.cancel_wait_quit();
            }
            let names: Vec<String> = saved_paths
                .iter()
                .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .collect();
            let title = if audio_failed {
                self.bar.prefs.lang.text().missing_sound.to_owned()
            } else if out.saved() == out.outputs.len() {
                self.bar.prefs.lang.text().videos_saved.to_owned()
            } else {
                format!(
                    "{} {}/{}",
                    self.bar.prefs.lang.text().saved_short,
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
            let retry = (deferred && out.source.as_ref().is_some_and(|p| p.is_file()))
                .then(|| out.session_id.clone());
            let partial = !full_success;
            let previous_notice = self.bar.notice_next;
            self.notice(title, message, partial, saved_paths.first().cloned(), None);
            let rows = self.output_rows(&out.outputs, retry.as_deref());
            if let Some(notice) = self
                .bar
                .notices
                .last_mut()
                .filter(|n| n.id > previous_notice)
            {
                notice.rows = rows;
                if partial {
                    notice.kind = crate::ui::toolbar::NoticeKind::Warning;
                }
            }
        } else {
            self.cancel_wait_quit();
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
        let unknown = self.bar.prefs.lang.text().unknown_error.to_owned();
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
                        error: o.error.clone(),
                        retry: None,
                    }
                } else {
                    toolbar::NoticeRow {
                        label,
                        path: None,
                        error: Some(o.error.clone().unwrap_or_else(|| unknown.clone())),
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
        self.bar.session_mic = None;
        self.bar.session_system = None;
        let elapsed = v.control.snapshot().elapsed;
        self.bar.folded = false;
        let cancelled = result.as_deref().is_ok_and(|s| s == recording::CANCELLED);
        if cancelled {
            self.bar.idle_since = None;
            return;
        }
        self.hidden = (self.tray_hidden || self.temp_open) && result.is_ok();
        if result.is_ok() {
            self.temp_open = false;
        }
        self.bar.idle_since = None;
        if !self.bar.selecting {
            self.bar.set_mode(Mode::Video);
            self.bar.selection = keep_video_selection(v.area, result.is_err());
        }
        if self.bar.confirm_open() {
            self.bar.panel = Panel::None;
        }
        match result {
            Ok(_) => {
                self.feedback.saved = Some((v.area, Instant::now()));
                self.remember(&v.path);
                self.notice(
                    self.bar.prefs.lang.text().video_saved.into(),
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
                self.cancel_wait_quit();
                self.error(format!("{e} · {}", v.path.display()));
                if !elapsed.is_zero() {
                    self.bar.source = Some(v.area);
                    self.bar.failed_video = Some(v.path);
                    let fail_title: String = self.bar.prefs.lang.text().video_save_failed.into();
                    if let Some(n) = self.bar.visible_notice_mut() {
                        n.title = fail_title;
                        n.kind = crate::ui::toolbar::NoticeKind::Error;
                        n.retry = Some((Mode::Video, v.area));
                    }
                }
            }
        }
    }
}

fn keep_video_selection(area: Region, keep: bool) -> Option<Region> {
    keep.then_some(area)
}

impl App {
    #[allow(clippy::too_many_arguments)]
    fn photo_title(
        &self,
        manual: bool,
        saved_ok: bool,
        copied_ok: bool,
        copy_failed: bool,
        save_failed: bool,
        error: bool,
    ) -> &'static str {
        let t = self.bar.prefs.lang.text();
        if manual {
            t.captured_not_saved
        } else if saved_ok && copied_ok {
            t.saved_and_copied
        } else if saved_ok && copy_failed {
            t.saved_copy_failed
        } else if copied_ok && save_failed {
            t.copied_save_failed
        } else if error {
            t.notice_photo_fail
        } else if copied_ok {
            t.notice_copied
        } else {
            t.notice_photo
        }
    }
    fn finish_photo_notice(
        &mut self,
        error: bool,
        manual: bool,
        save_failed: bool,
        copy_failed: bool,
    ) {
        if let Some(notice) = self.bar.visible_notice_mut() {
            if error {
                notice.save_failed = save_failed;
                notice.copy_failed = copy_failed;
            }
            if manual {
                notice.kind = crate::ui::toolbar::NoticeKind::Pending;
                notice.error = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn video_success_clears_selection_even_when_remember_area_is_on() {
        let area = Region::between((10, 10), (110, 110)).unwrap();
        assert_eq!(keep_video_selection(area, false), None);
        assert_eq!(keep_video_selection(area, true), Some(area));
    }
}

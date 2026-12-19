use super::*;
use crate::core::export::resolve;
use crate::features::export::{self, validate, ExportSet};
use crate::ui::toolbar::{ExportPayload, ExportView, Panel};
impl App {
    pub(super) fn export_source(&self) -> Region {
        self.bar.bar_source().unwrap_or(self.overlay.screen)
    }
    pub(super) fn export_source_size(&self) -> (u32, u32) {
        let r = self.export_source();
        (r.w.max(2) as u32, r.h.max(2) as u32)
    }
    pub(super) fn export_plan(
        &self,
        set: &ExportSet,
    ) -> Result<resolve::ResolvedPlan, Vec<validate::Issue>> {
        let session = format!(
            "{}-{:x}",
            chrono::Local::now().format("%Y%m%d-%H%M%S"),
            self.jobs.next + 1
        );
        resolve::resolve(
            set,
            &resolve::PlanInput {
                source: self.export_source(),
                sources: self.bar.sources.areas(),
                source_fps: self.bar.source_fps(),
                dir: self.bar.prefs.directories[1].clone(),
                prefix: self.bar.prefs.prefix.clone(),
                session,
                probe: self.bar.prefs.export.probe.clone(),
                source_mode: self.bar.prefs.sources,
                merge_layout: self.bar.prefs.merge_layout,
                vi: self.bar.prefs.lang == crate::i18n::Language::Vi,
            },
        )
    }
    pub(super) fn refresh_export_issues(&mut self) {
        let (w, h) = self.export_source_size();
        self.bar.export.issues =
            validate::validate_source(&self.bar.prefs.export.draft, (w, h), self.bar.source_fps());
        if let Some(issue) = validate::background_file_issue(&self.bar.prefs.export.draft) {
            self.bar.export.issues.push(issue);
        }
    }
    pub(super) fn open_export(&mut self) {
        let len = self.bar.prefs.export.draft.outputs.len();
        self.bar.export.editing = self.bar.export.editing.min(len.saturating_sub(1));
        self.refresh_export_issues();
        self.bar.export.view = ExportView::Basic;
        self.bar.export.editor = None;
        self.bar.export.large = false;
        self.bar.panel = Panel::Settings;
        self.bar.group = crate::ui::toolbar::EXPORT_GROUP;
        self.bar.folded = false;
        self.bar.notice_at = None;
    }
    pub(super) fn apply_export(&mut self) {
        self.refresh_export_issues();
        if self.bar.export.issues.iter().any(|i| i.is_error()) {
            self.bar.export.view = ExportView::Basic;
            return;
        }
        let issues = self.bar.prefs.export.apply();
        if issues.iter().any(|i| i.is_error()) {
            self.bar.export.issues = issues;
            return;
        }
        if let Some(applied) = self.bar.prefs.export.applied.clone() {
            export::migrate::sync_legacy(&applied, &mut self.bar.prefs.video);
        }
        self.bar.panel = Panel::Settings;
        self.bar.group = 2;
        let count = self.bar.prefs.export.applied_outputs();
        let title = self
            .bar
            .prefs
            .tr("Đã áp dụng bộ xuất", "Export set applied")
            .to_owned();
        self.notice(
            title,
            format!("{count} {}", self.bar.prefs.tr("đầu ra", "outputs")),
            false,
            None,
            None,
        );
    }
    pub(super) fn check_export(&mut self) {
        if self.bar.export.checking {
            return;
        }
        self.refresh_export_issues();
        let set = self.bar.prefs.export.draft.clone();
        let Ok(plan) = self.export_plan(&set) else {
            self.bar.export.view = ExportView::Check;
            return;
        };
        self.bar.export.view = ExportView::Check;
        self.bar.export.check = None;
        self.bar.export.checking = true;
        let bus = self.shell.bus.clone();
        let mut cache = self.bar.prefs.export.probe.clone();
        let dir = plan
            .outputs
            .first()
            .and_then(|o| o.final_path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.bar.prefs.directories[1].clone());
        std::thread::spawn(move || {
            let support = export::probe::detect(&mut cache);
            let report = export::probe::report(&plan, support, &dir);
            bus.send(Action::ExportChecked(report, cache));
        });
    }
    pub(super) fn preview_export(&mut self) {
        if self.bar.export.previewing {
            return;
        }
        let set = self.bar.prefs.export.draft.clone();
        let Ok(plan) = self.export_plan(&set) else {
            self.bar.export.view = ExportView::Basic;
            return;
        };
        self.bar.export.view = ExportView::Preview;
        self.bar.export.previews = None;
        self.bar.export.previewing = true;
        let bus = self.shell.bus.clone();
        let area = self.export_source();
        let t = *self.bar.prefs.lang.text();
        let vi = self.bar.prefs.lang == crate::i18n::Language::Vi;
        std::thread::spawn(move || match capture::screenshot(area, &t) {
            Ok(frame) => {
                let items = plan
                    .outputs
                    .iter()
                    .map(|o| {
                        let label = format!(
                            "{} · {}×{} · {}",
                            o.name,
                            o.width,
                            o.height,
                            o.composition.background.label(vi)
                        );
                        let bg_image = match &o.composition.background {
                            export::Background::Image { path } => {
                                image::open(path).ok().map(|i| i.to_rgba8())
                            }
                            _ => None,
                        };
                        (
                            label,
                            export::preview::render(
                                &frame,
                                (o.width, o.height),
                                &o.composition,
                                bg_image.as_ref(),
                            ),
                        )
                    })
                    .collect();
                bus.send(Action::ExportPreviewed(items));
            }
            Err(e) => bus.send(Action::Error(e)),
        });
    }
    pub(super) fn import_export(&mut self) {
        let bus = self.shell.bus.clone();
        let Some((guard, dialog)) = super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
        else {
            return;
        };
        let invalid = self
            .bar
            .prefs
            .tr("Không phải bộ xuất hợp lệ", "Not a valid export set")
            .to_owned();
        std::thread::spawn(move || {
            let _guard = guard;
            let Some(path) = dialog.add_filter("JSON", &["json"]).pick_file() else {
                return;
            };
            let result = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| parse_export(&bytes, &invalid));
            bus.send(Action::ExportImported(result));
        });
    }
    pub(super) fn pick_export_source(&mut self) {
        if self.bar.export.picking_source {
            return;
        }
        let bus = self.shell.bus.clone();
        let Some((guard, dialog)) = super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
        else {
            return;
        };
        self.bar.export.picking_source = true;
        let cancelled = self
            .bar
            .prefs
            .tr("Đã hủy chọn ảnh thử", "Test image selection cancelled");
        std::thread::spawn(move || {
            let _guard = guard;
            let result = dialog
                .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp"])
                .pick_file()
                .ok_or_else(|| cancelled.to_owned())
                .and_then(|p| {
                    image::open(&p)
                        .map(|i| {
                            let key = p.display().to_string();
                            (std::sync::Arc::new(i.to_rgba8()), key)
                        })
                        .map_err(|e| e.to_string())
                });
            bus.send(Action::ExportSource(result));
        });
    }
    pub(super) fn grab_export_source(&mut self) {
        if self.bar.export.picking_source {
            return;
        }
        self.bar.export.picking_source = true;
        let bus = self.shell.bus.clone();
        let area = self.export_source();
        let t = *self.bar.prefs.lang.text();
        std::thread::spawn(move || {
            let result = capture::screenshot(area, &t)
                .map(|img| {
                    let arc = std::sync::Arc::new(img);
                    let key = format!("grab-{:p}", std::sync::Arc::as_ptr(&arc));
                    (arc, key)
                })
                .map_err(|e| e.to_string());
            bus.send(Action::ExportSource(result));
        });
    }
    pub(super) fn pick_export_background(&mut self, index: usize) {
        if self.bar.export.picking_bg {
            return;
        }
        let bus = self.shell.bus.clone();
        let Some((guard, dialog)) = super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
        else {
            return;
        };
        self.bar.export.picking_bg = true;
        std::thread::spawn(move || {
            let _guard = guard;
            if let Some(path) = dialog
                .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp"])
                .pick_file()
            {
                bus.send(Action::ExportBackground(index, path));
            }
        });
    }
    pub(super) fn export_json(&mut self) {
        let set = self.bar.prefs.export.draft.clone();
        let bus = self.shell.bus.clone();
        let Some((guard, dialog)) = super::dialog::dialog(&bus, self.bar.prefs.always_on_top)
        else {
            return;
        };
        std::thread::spawn(move || {
            let _guard = guard;
            let Some(path) = dialog
                .set_file_name("rust-shot-export.json")
                .add_filter("JSON", &["json"])
                .save_file()
            else {
                return;
            };
            let payload = serde_json::json!({"version": 1, "set": set});
            let result = std::fs::write(&path, serde_json::to_vec_pretty(&payload).unwrap())
                .map_err(|e| e.to_string());
            bus.send(match result {
                Ok(()) => Action::Saved(Some(Ok(path))),
                Err(e) => Action::Error(e),
            });
        });
    }
}

fn parse_export(bytes: &[u8], invalid: &str) -> Result<ExportPayload, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if value.get("templates").is_some() {
        if let Ok(cfg) = serde_json::from_value::<export::ExportConfig>(value.clone()) {
            return Ok(ExportPayload::Templates(cfg.templates));
        }
    }
    if value.get("set").is_some() {
        if let Ok(t) = serde_json::from_value::<export::UserTemplate>(value.clone()) {
            return Ok(ExportPayload::Set(t.set));
        }
    }
    if value.get("outputs").is_some() {
        let set: ExportSet = serde_json::from_value(value).map_err(|e| e.to_string())?;
        return Ok(ExportPayload::Set(set));
    }
    Err(invalid.to_owned())
}

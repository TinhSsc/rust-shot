use super::*;
use crate::core::export::OutputDraft;
use crate::core::source::SourceMode;
use crate::ui::toolbar::panels::combo_row;

fn clear_button(ui: &mut Ui, text: Option<&str>, tip: &str) -> Response {
    let img = Icon::Close.button_image(ui.ctx(), 11.);
    let button = match text {
        Some(label) => Button::image_and_text(img, label),
        None => Button::image(img),
    };
    let r = ui
        .add(button.small().image_tint_follows_text_color(true))
        .on_hover_text(tip);
    if text.is_none() {
        r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tip));
    }
    r
}

pub(super) fn height(cfg: &crate::core::export::ExportConfig) -> u32 {
    cfg.extra
        .get("shared_height")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32
}

pub(super) fn quality(cfg: &crate::core::export::ExportConfig) -> Quality {
    cfg.extra
        .get("shared_quality")
        .and_then(|q| serde_json::from_value(q.clone()).ok())
        .unwrap_or_default()
}

pub(super) fn append(a: &mut State, container: crate::core::export::Container) {
    let fps = a.source_fps();
    let cfg = &mut a.prefs.export;
    let (id, suffix) = crate::core::export::free_output_id(&cfg.draft.outputs);
    let mut out = OutputDraft {
        name: format!("{} ({id})", container.label()),
        id,
        ..Default::default()
    };
    out.file.suffix = suffix;
    out.encode.container = container;
    out.encode.codec = container.codec();
    resize(&mut out, height(cfg));
    out.apply_quality(quality(cfg), None, fps);
    cfg.extra.remove(&format!("size:{}", out.id));
    cfg.extra.remove(&format!("quality:{}", out.id));
    cfg.draft.template.clear();
    cfg.draft.outputs.push(out);
}

pub(crate) fn file_count(outputs: usize, regions: usize, mode: SourceMode) -> usize {
    let groups = match mode {
        SourceMode::Separate => regions,
        SourceMode::Both if regions > 1 => regions + 1,
        _ => 1,
    };
    outputs * groups
}

fn resolution(ui: &mut Ui, vi: bool, height: &mut u32) {
    let t = crate::i18n::text(vi);
    combo_row(
        ui,
        "resolution",
        t.resolution,
        height,
        150.,
        vec![
            (0, t.source_frame.into()),
            (480, "854 × 480".into()),
            (720, "1280 × 720".into()),
            (1080, "1920 × 1080".into()),
        ],
    );
}

fn resize(out: &mut OutputDraft, height: u32) {
    out.follow_source = height == 0;
    out.ratio = if height == 0 { "source" } else { "16:9" }.into();
    if height != 0 {
        out.width = (height * 16).div_ceil(9);
        out.height = height;
    }
}

pub(in crate::ui::toolbar::options::show) fn shared(ui: &mut Ui, a: &mut State, vi: bool) {
    let t = crate::i18n::text(vi);
    let fps = a.source_fps();
    let cfg = &mut a.prefs.export;
    let prev = height(cfg);
    let mut height = prev;
    resolution(ui, vi, &mut height);
    let old = quality(cfg);
    let mut quality = old;
    combo_row(
        ui,
        "shared-quality",
        t.quality,
        &mut quality,
        150.,
        Quality::all_quick()
            .into_iter()
            .map(|q| (q, q.label(vi).to_owned()))
            .collect(),
    );
    if height == prev && quality == old {
        return;
    }
    for out in &mut cfg.draft.outputs {
        if height != prev
            && (out.follow_source && prev == 0 || !out.follow_source && out.height == prev)
            && !cfg.extra.contains_key(&format!("size:{}", out.id))
        {
            resize(out, height);
        }
        if quality != old
            && out.quality == old
            && !cfg.extra.contains_key(&format!("quality:{}", out.id))
        {
            let size = crate::core::export::frame::output_size(out, None).known();
            out.apply_quality(quality, size, if out.fps_source { fps } else { out.fps });
        }
    }
    cfg.extra.insert("shared_height".into(), height.into());
    cfg.extra
        .insert("shared_quality".into(), serde_json::json!(quality));
}

pub(super) fn overrides(ui: &mut Ui, a: &mut State, index: usize, vi: bool) -> bool {
    use crate::core::export::Container;
    let fps = a.source_fps();
    let t = crate::i18n::text(vi);
    let cfg = &mut a.prefs.export;
    let common = height(cfg);
    let base = quality(cfg);
    let out = &mut cfg.draft.outputs[index];
    ui.text_edit_singleline(&mut out.name);
    let container = out.encode.container;
    combo_row(
        ui,
        "container",
        t.format,
        &mut out.encode.container,
        150.,
        Container::all()
            .into_iter()
            .map(|c| (c, c.label().into()))
            .collect(),
    );
    if out.encode.container != container {
        out.encode.codec = out.encode.container.codec();
        out.encode.encoder = Default::default();
    }
    let gif = out.encode.container == Container::Gif;
    let size_key = format!("size:{}", out.id);
    let quality_key = format!("quality:{}", out.id);
    let mut h = if out.follow_source { 0 } else { out.height };
    let size = cfg.extra.contains_key(&size_key) || h != common;
    let mut own = cfg.extra.contains_key(&quality_key) || out.quality != base;
    if !out.fps_source {
        ui.horizontal(|ui| {
            ui.label(t.source_rate);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if clear_button(ui, None, t.common_output).clicked() {
                    out.fps_source = true;
                }
                ui.add(DragValue::new(&mut out.fps).range(1..=240).suffix(" FPS"));
            });
        });
    }
    if size {
        ui.horizontal(|ui| {
            let prev = h;
            ui.allocate_ui(vec2((ui.available_width() - 32.).max(80.), 32.), |ui| {
                resolution(ui, vi, &mut h)
            });
            if prev != h {
                resize(out, h);
            }
            if clear_button(ui, None, t.common_output).clicked() {
                cfg.extra.remove(&size_key);
                resize(out, common);
            }
        });
    }
    if own && !gif && clear_button(ui, Some(t.quality), t.common_output).clicked() {
        cfg.extra.remove(&quality_key);
        out.apply_quality(base, None, fps);
        own = false;
    }
    if !gif
        && out.audio.mode == AudioMode::Off
        && clear_button(ui, Some(t.no_audio_short), t.common_output).clicked()
    {
        out.audio.mode = AudioMode::IfPresent;
    }
    if !out.file.suffix.is_empty() {
        ui.horizontal(|ui| {
            ui.label(t.suffix);
            ui.add(eframe::egui::TextEdit::singleline(&mut out.file.suffix).desired_width(110.));
            if clear_button(ui, None, t.delete).clicked() {
                out.file.suffix.clear();
            }
        });
    }
    ui.menu_button(t.flow_override, |ui| {
        if out.fps_source && ui.button(t.source_rate).clicked() {
            out.fps_source = false;
            out.fps = fps;
            ui.close_menu();
        }
        if !size && ui.button(t.resolution).clicked() {
            cfg.extra.insert(size_key, true.into());
            ui.close_menu();
        }
        if !own && !gif && ui.button(t.quality).clicked() {
            cfg.extra.insert(quality_key, true.into());
            own = true;
            ui.close_menu();
        }
        if !gif && out.audio.mode != AudioMode::Off && ui.button(t.no_audio_short).clicked() {
            out.audio.mode = AudioMode::Off;
            ui.close_menu();
        }
        if out.file.suffix.is_empty() && ui.button(t.suffix).clicked() {
            out.file.suffix = out.id.clone();
            ui.close_menu();
        }
    });
    own && !gif
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_webm_shared_config_inherits_without_mutating_first() {
        let mut a = State::default();
        a.prefs.export.draft = ExportSet::default();
        let first = a.prefs.export.draft.outputs[0].clone();
        a.prefs
            .export
            .extra
            .insert("shared_height".into(), 720.into());
        append(&mut a, crate::core::export::Container::Webm);
        let outputs = &a.prefs.export.draft.outputs;
        assert_eq!(first, outputs[0]);
        assert!(outputs[1].fps_source);
        assert_eq!((outputs[1].width, outputs[1].height), (1280, 720));
        assert_eq!(outputs[1].encode.codec, crate::core::export::Codec::Vp9);
    }
    #[test]
    fn count_multiple_regions_matches_expansion() {
        assert_eq!(file_count(2, 2, SourceMode::Separate), 4);
        assert_eq!(file_count(1, 2, SourceMode::Both), 3);
        assert_eq!(file_count(2, 1, SourceMode::Both), 2);
    }
}

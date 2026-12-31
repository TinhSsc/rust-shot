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

include!("shared_overrides_1.rsinc");

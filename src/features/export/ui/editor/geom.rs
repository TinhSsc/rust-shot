use super::*;

pub(crate) fn uv() -> Rect {
    Rect::from_min_max(pos2(0., 0.), pos2(1., 1.))
}

pub(crate) fn out_size(draft: &OutputDraft, a: &Ctx) -> (u32, u32) {
    if draft.follow_source {
        a.bar_source()
            .map_or((1920, 1080), |r| (r.w.max(2) as u32, r.h.max(2) as u32))
    } else {
        (draft.width.max(2), draft.height.max(2))
    }
}

pub(crate) fn ratio_size(key: &str) -> (u32, u32) {
    match key {
        "16:9" => (1920, 1080),
        "9:16" => (1080, 1920),
        "1:1" => (1080, 1080),
        "4:5" => (1080, 1350),
        "21:9" => (2560, 1080),
        _ => (1920, 1080),
    }
}

pub(crate) fn ratio_key(draft: &OutputDraft) -> String {
    if draft.follow_source {
        "source".into()
    } else if !draft.ratio.is_empty() && draft.ratio != "custom" {
        draft.ratio.clone()
    } else {
        catalog::ratio_label(draft.width, draft.height)
    }
}

pub(crate) fn ratio_text(draft: &OutputDraft, vi: bool) -> String {
    if draft.follow_source {
        if vi {
            "Theo nguồn".into()
        } else {
            "Source".into()
        }
    } else if !draft.ratio.is_empty() && draft.ratio != "custom" {
        draft.ratio.clone()
    } else {
        catalog::ratio_label(draft.width, draft.height)
    }
}

pub(crate) fn canvas_rect(widget: Rect, out: (u32, u32)) -> Rect {
    let r = out.0.max(2) as f32 / out.1.max(2) as f32;
    let w = widget.width().min(widget.height() * r);
    let h = w / r;
    Rect::from_center_size(widget.center(), vec2(w, h))
}

pub(crate) fn centre(ed: &mut EditorState) {
    let mut c = ed.draft.comp();
    c.offset = [0.0, 0.0];
    c.layout = FrameLayout::Free;
    ed.draft.set_comp(c);
}

pub(crate) fn clamp_zoom(z: f32) -> f32 {
    z.clamp(0.05, 5.0)
}

pub(crate) fn set_zoom(ed: &mut EditorState, z: f32) {
    let mut c = ed.draft.comp();
    c.zoom = clamp_zoom(z);
    c.layout = FrameLayout::Free;
    ed.draft.set_comp(c);
}

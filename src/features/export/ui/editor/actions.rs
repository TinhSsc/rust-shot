use super::*;
use crate::ui::toolbar::icon_button;

pub(crate) fn editor_actions(ui: &mut Ui, a: &mut Ctx, cmd: &mut Option<Action>) {
    let toggle = if a.export.large {
        a.prefs.lang.text().shrink
    } else {
        a.prefs.lang.text().enlarge
    };
    if ui.link(toggle).clicked() {
        a.export.large = !a.export.large;
    }
    ui.menu_button(a.prefs.lang.text().source_2, |ui| {
        if ui.button(a.prefs.lang.text().open_image_2).clicked() {
            *cmd = Some(Action::PickExportSource);
            ui.close_menu();
        }
        if ui.button(a.prefs.lang.text().grab_source).clicked() {
            *cmd = Some(Action::GrabExportSource);
            ui.close_menu();
        }
    });
}
pub(crate) fn apply_ratio(ed: &mut EditorState, key: &str, a: &Ctx) {
    let out_now = out_size(&ed.draft, a);
    let mut c = ed.draft.comp();
    if key == "source" {
        ed.draft.follow_source = true;
        ed.draft.ratio = "source".into();
    } else if key == "custom" {
        if ed.draft.follow_source {
            ed.draft.width = out_now.0;
            ed.draft.height = out_now.1;
        }
        ed.draft.follow_source = false;
        ed.draft.ratio = "custom".into();
    } else {
        ed.draft.follow_source = true;
        ed.draft.ratio = key.into();
    }
    let new_out = out_size(&ed.draft, a);
    if c.layout != FrameLayout::Free {
        let layout = c.layout;
        compose::apply_layout(&mut c, layout, out_now, new_out);
    }
    ed.draft.set_comp(c);
}

pub(crate) fn reset(ed: &mut EditorState, src: (u32, u32), out: (u32, u32)) {
    let mut c = crate::features::export::Composition::default();
    compose::apply_layout(&mut c, FrameLayout::Contain, src, out);
    ed.draft.set_comp(c);
}

pub(crate) fn nudge(ui: &Ui, ed: &mut EditorState, _a: &Ctx) {
    let (dx, dy, fast) = ui.input(|i| {
        let fast = i.modifiers.shift;
        let mut dx = 0.0;
        let mut dy = 0.0;
        if i.key_pressed(Key::ArrowLeft) {
            dx -= 1.0;
        }
        if i.key_pressed(Key::ArrowRight) {
            dx += 1.0;
        }
        if i.key_pressed(Key::ArrowUp) {
            dy -= 1.0;
        }
        if i.key_pressed(Key::ArrowDown) {
            dy += 1.0;
        }
        (dx, dy, fast)
    });
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    let step = if fast { 0.02 } else { 0.002 };
    let mut c = ed.draft.comp();
    c.offset[0] = (c.offset[0] + dx * step).clamp(-100., 100.);
    c.offset[1] = (c.offset[1] + dy * step).clamp(-100., 100.);
    c.layout = FrameLayout::Free;
    ed.draft.set_comp(c);
}

pub(crate) fn editor_header(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    p: &theme::Palette,
    wide: bool,
) -> bool {
    let mut keep = true;
    ui.horizontal(|ui| {
        let (r, back) = ui.allocate_exact_size(vec2(26., 26.), Sense::click());
        Icon::ArrowLeft.paint_motion(
            ui,
            back.id,
            r.center(),
            if back.hovered() { p.blue } else { p.muted },
            18.,
            back.hovered(),
            back.clicked(),
            0.,
            ui.style().animation_time <= 0.,
        );
        let back = back.on_hover_text(a.prefs.lang.text().back_2);
        if back.clicked() {
            keep = false;
        }
        ui.label(RichText::new(a.prefs.lang.text().frame_editor).font(theme::strong(18.)));
        {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                editor_actions(ui, a, cmd);
                if a.export.large != wide {
                    ed.detail = a.export.large;
                }
            });
        }
    });
    if let Some(e) = &a.export.source_error {
        ui.add(Label::new(RichText::new(e).size(11.).color(p.warning)).truncate())
            .on_hover_text(e);
    }
    keep
}

pub(crate) fn editor_sync_staged(ui: &mut Ui, a: &mut Ctx, ed: &mut EditorState, count: usize) {
    if a.export.staged.len() != count {
        a.export.staged = a.prefs.export.draft.outputs.clone();
    }
    if let Some(i) = chips(ui, a, ed.index) {
        a.export.staged[ed.index] = ed.draft.clone();
        ed.index = i;
        ed.draft = a.export.staged[i].clone();
        ed.view_ratio = None;
        ed.drag = None;
    }
}

pub(crate) fn editor_zoom_row(ui: &mut Ui, a: &mut Ctx, ed: &mut EditorState) {
    ui.horizontal(|ui| {
        let p = theme::active(ui.ctx());
        let t = a.prefs.lang.text();
        ui.label(t.zoom);
        let (minus, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
        if icon_button(ui, Icon::Minus, minus, t.zoom_out, &p, 13.).clicked() {
            let z = ed.draft.comp().zoom;
            set_zoom(ed, z * 0.88);
        }
        let mut z = ed.draft.comp().zoom;
        if ui
            .add(theme::slider(
                Slider::new(&mut z, 0.05..=5.0).show_value(false),
            ))
            .changed()
        {
            set_zoom(ed, z);
        }
        let (plus, _) = ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
        if icon_button(ui, Icon::Plus, plus, t.zoom_in, &p, 13.).clicked() {
            let z = ed.draft.comp().zoom;
            set_zoom(ed, z * 1.14);
        }
        ui.label(
            RichText::new(format!("{}%", (ed.draft.comp().zoom * 100.).round()))
                .font(theme::strong(13.)),
        );
        if ui.link(a.prefs.lang.text().centre).clicked() {
            centre(ed);
        }
    });
}

pub(crate) fn editor_layout_row(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    wide: bool,
    stage: &Stage,
) {
    let (src_size, out) = (stage.src_size, stage.out);
    ui.horizontal(|ui| {
        editor_ratio_row(ui, a, ed);
        editor_layout_bg_row(ui, a, ed, cmd, src_size, out, wide);
    });
}

fn editor_ratio_row(ui: &mut Ui, a: &mut Ctx, ed: &mut EditorState) {
    let selected = ratio_text(&ed.draft, vi(a));
    let current = ratio_key(&ed.draft);
    let source_label = a.prefs.lang.text().source;
    let custom_label = a.prefs.lang.text().custom;
    let mut picked: Option<&'static str> = None;
    combo("ed-ratio")
        .selected_text(selected)
        .width(86.)
        .show_ui(ui, |ui| {
            for (key, label) in [
                ("source", source_label),
                ("16:9", "16:9"),
                ("9:16", "9:16"),
                ("1:1", "1:1"),
                ("4:5", "4:5"),
                ("21:9", "21:9"),
                ("custom", custom_label),
            ] {
                if ui.selectable_label(current == key, label).clicked() {
                    picked = Some(key);
                }
            }
        });
    if let Some(key) = picked {
        apply_ratio(ed, key, a);
    }
}

fn editor_layout_bg_row(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    src_size: (u32, u32),
    out: (u32, u32),
    wide: bool,
) {
    let layout = ed.draft.comp().layout;
    let mut pick_layout = layout;
    combo("ed-layout")
        .selected_text(layout.label(vi(a)))
        .width(101.)
        .show_ui(ui, |ui| {
            for l in FrameLayout::all() {
                ui.selectable_value(&mut pick_layout, l, l.label(vi(a)));
            }
        });
    if pick_layout != layout {
        let mut c = ed.draft.comp();
        compose::apply_layout(&mut c, pick_layout, src_size, out);
        ed.draft.set_comp(c);
    }
    let bg = ed.draft.comp().background;
    let mut pick_bg = bg.clone();
    combo("ed-bg")
        .selected_text(bg.label(vi(a)))
        .width(101.)
        .show_ui(ui, |ui| {
            let cur = bg.key();
            for kind in ["blur", "solid", "gradient", "image", "transparent"] {
                if ui
                    .selectable_label(cur == kind, preview_bg_label(kind, vi(a)))
                    .clicked()
                {
                    pick_bg = background_for(kind, &bg);
                }
            }
        });
    if pick_bg.key() != bg.key() {
        set_background(ed, pick_bg, cmd);
    }
    if ui
        .selectable_label(ed.detail, a.prefs.lang.text().detail)
        .clicked()
    {
        ed.detail = !ed.detail;
        if ed.detail && !wide {
            a.export.large = true;
        }
    }
}

pub(crate) fn editor_detail_panel(
    ui: &mut Ui,
    a: &mut Ctx,
    ed: &mut EditorState,
    cmd: &mut Option<Action>,
    p: &theme::Palette,
) {
    if ed.detail {
        ScrollArea::vertical()
            .id_salt("frame-details")
            .max_height((ui.available_height() - 48.).max(32.))
            .show(ui, |ui| {
                detail_row(ui, a, ed, cmd, p);
            });
    }
}

use super::panels;
use eframe::egui::*;

pub fn style_panel(ui: &mut Ui, reduce: bool) {
    let p = panels(ui);
    let style = ui.style_mut();
    style.animation_time = if reduce { 0. } else { 0.10 };
    let v = &mut style.visuals;
    v.selection.bg_fill = p.tab_active;
    v.selection.stroke.color = p.blue;
    v.override_text_color = Some(p.text);
    v.error_fg_color = p.danger;
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.well;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1_f32, p.edge);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, p.divider);
    v.widgets.noninteractive.fg_stroke.color = p.text;
    for (w, fill, border) in [
        (&mut v.widgets.inactive, p.well, p.edge),
        (&mut v.widgets.hovered, p.tab_active, p.blue),
        (&mut v.widgets.active, p.tab_active, p.blue),
        (&mut v.widgets.open, p.tab_active, p.blue),
    ] {
        w.weak_bg_fill = fill;
        w.bg_fill = fill;
        w.bg_stroke = Stroke::new(1_f32, border);
        w.fg_stroke.color = p.text;
        w.corner_radius = CornerRadius::same(8);
        w.expansion = 0.;
    }
    style.spacing.item_spacing = vec2(8., 6.);
    style.spacing.interact_size.y = 28.;
    style.spacing.button_padding = vec2(10., 5.);
    style.spacing.scroll.bar_width = 6.;
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style.text_styles.insert(TextStyle::Button, strong(13.));
    style.text_styles.insert(TextStyle::Heading, strong(17.));
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Strong".into()))
}

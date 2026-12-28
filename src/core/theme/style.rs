use super::panels;
use eframe::egui::*;

impl super::Palette {
    pub fn elevation(&self, blur: u8) -> Shadow {
        Shadow {
            offset: [0, 1],
            blur,
            spread: 0,
            color: self.shadow.gamma_multiply(0.48),
        }
    }
}

pub fn style_panel(ui: &mut Ui, reduce: bool) {
    let p = panels(ui);
    let style = ui.style_mut();
    style.animation_time = if reduce { 0. } else { 0.10 };
    let v = &mut style.visuals;
    v.selection.bg_fill = p.tab_active;
    v.selection.stroke.color = p.blue;
    v.override_text_color = Some(p.text);
    v.error_fg_color = p.danger;
    v.extreme_bg_color = p.well;
    v.faint_bg_color = p.well;
    v.window_fill = p.surface;
    v.popup_shadow = p.elevation(8);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_stroke = Stroke::new(1_f32, p.edge);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, p.divider);
    v.widgets.noninteractive.fg_stroke.color = p.text;
    for (w, fill, border) in [
        (&mut v.widgets.inactive, p.well, p.edge),
        (
            &mut v.widgets.hovered,
            p.well.lerp_to_gamma(p.blue, 0.08),
            p.edge.lerp_to_gamma(p.blue, 0.45),
        ),
        (&mut v.widgets.active, p.tab_active, p.blue),
        (&mut v.widgets.open, p.tab_active, p.blue),
    ] {
        w.weak_bg_fill = fill;
        w.bg_fill = fill;
        w.bg_stroke = Stroke::new(1_f32, border);
        w.fg_stroke.color = p.text;
        w.corner_radius = CornerRadius::same(7);
        w.expansion = 0.;
    }
    style.spacing.item_spacing = vec2(8., 6.);
    style.spacing.interact_size.y = 28.;
    style.spacing.button_padding = vec2(10., 5.);
    style.spacing.slider_rail_height = 4.;
    style.spacing.scroll.bar_width = 6.;
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style.text_styles.insert(TextStyle::Button, strong(13.));
    style.text_styles.insert(TextStyle::Heading, strong(17.));
}

pub fn slider(slider: Slider<'_>) -> impl Widget + '_ {
    move |ui: &mut Ui| {
        // Keep the native slider's id, keyboard handling and hit rectangle.
        let previous = ui.style().clone();
        let p = panels(ui);
        let v = ui.visuals_mut();
        v.slider_trailing_fill = true;
        v.selection.bg_fill = p.blue;
        let w = &mut v.widgets;
        w.inactive.bg_fill = p.edge;
        for (state, expansion) in [
            (&mut w.inactive, -2.),
            (&mut w.hovered, -1.),
            (&mut w.active, -2.),
        ] {
            state.fg_stroke = Stroke::new(2_f32, p.blue);
            state.expansion = expansion;
        }
        let response = slider.ui(ui);
        ui.set_style(previous);
        response
    }
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Strong".into()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn slider_styled_preserves_native_bounds_and_restores_style() {
        use super::*;
        let ctx = Context::default();
        super::super::install(&ctx);
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                style_panel(ui, true);
                let initial = ui.style().clone();
                let mut value = 50;
                let native = ui.add(Slider::new(&mut value, 0..=100).suffix("%"));
                let styled = ui.add(slider(Slider::new(&mut value, 0..=100).suffix("%")));
                assert_eq!(native.rect.size(), styled.rect.size());
                assert_eq!(native.interact_rect.size(), styled.interact_rect.size());
                assert_eq!(ui.style(), &initial);
            });
        });
    }

    #[test]
    fn panel_colors_default_and_system_themes_keep_text_readable() {
        use super::super::*;
        let contrast = |a: Color32, b: Color32| {
            let luma = |color: Color32| {
                let rgb = Rgba::from(color);
                0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b() + 0.05
            };
            let (x, y) = (luma(a), luma(b));
            x.max(y) / x.min(y)
        };
        for theme in [0, DEFAULT_THEME] {
            for dark in [false, true] {
                let p = palette_for(theme, dark);
                for (fg, bg) in [
                    (p.text, p.well),
                    (p.muted_panel, p.surface),
                    (p.blue, p.tab_active),
                    (p.on_accent, p.blue),
                ] {
                    assert!(contrast(fg, bg) >= 4.5, "theme={theme}, dark={dark}");
                }
            }
        }
    }
}

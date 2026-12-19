use super::*;

pub(crate) fn title_tabs(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(a, "Xuất video", "Video export")).font(theme::strong(18.)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let mut view = a.export.view;
            if ui
                .selectable_label(view == ExportView::Advanced, tr(a, "Nâng cao", "Advanced"))
                .clicked()
            {
                view = ExportView::Advanced;
            }
            if ui
                .selectable_label(view == ExportView::Basic, tr(a, "Cơ bản", "Basic"))
                .clicked()
            {
                view = ExportView::Basic;
            }
            if view != a.export.view {
                a.export.view = view;
                if view != ExportView::Editor {
                    a.export.editor = None;
                }
            }
        });
    });
    let _ = p;
}

pub(crate) fn basic(ui: &mut Ui, a: &mut Ctx) -> Option<Action> {
    let p = theme::panels(ui);
    clamp_editing(a);
    title_tabs(ui, a, &p);
    ui.add_space(4.);
    basic_template_card(ui, a, &p);
    basic_outputs(ui, a, &p);
    let mut cmd = None;
    if let Some(e) = &a.export.source_error {
        ui.label(RichText::new(e).size(11.).color(p.warning));
    }
    cmd = footer(ui, a, &p, cmd);
    cmd
}

fn basic_template_card(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let (card, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.), Sense::click());
    ui.painter().rect_filled(card, 10, p.well);
    Icon::Grid.paint(ui, pos2(card.left() + 20., card.center().y), p.blue, 18.);
    let stored = a.prefs.export.draft.template.clone();
    let name = if stored.trim().is_empty() {
        tr(a, "Bộ tuỳ chỉnh", "Custom set").to_owned()
    } else {
        catalog::template_label(&stored, vi(a)).to_owned()
    };
    ui.painter().text(
        pos2(card.left() + 40., card.center().y - 8.),
        Align2::LEFT_CENTER,
        name,
        theme::strong(14.),
        p.text,
    );
    ui.painter().text(
        pos2(card.left() + 40., card.center().y + 10.),
        Align2::LEFT_CENTER,
        format!(
            "{} {}",
            a.prefs.export.draft.outputs.len(),
            tr(a, "tệp từ một lần quay", "files per recording")
        ),
        FontId::proportional(12.),
        p.muted,
    );
    ui.painter().text(
        pos2(card.right() - 26., card.center().y),
        Align2::RIGHT_CENTER,
        tr(a, "Đổi mẫu", "Change"),
        theme::strong(13.),
        p.blue,
    );
    Icon::ChevronRight.paint(ui, pos2(card.right() - 12., card.center().y), p.blue, 14.);
    if resp.clicked() {
        a.export.view = ExportView::Library;
    }
}

fn basic_outputs(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    ui.add_space(6.);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr(a, "Nơi đăng và kích thước", "Where it goes and size"))
                .size(12.)
                .color(p.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(83.);
            ui.label(
                RichText::new(tr(a, "Chất lượng", "Quality"))
                    .size(12.)
                    .color(p.muted),
            );
        });
    });

    let count = a.prefs.export.draft.outputs.len();
    ScrollArea::vertical()
        .id_salt("export-basic-list")
        .max_height(190.)
        .show(ui, |ui| {
            for index in 0..count {
                if output_row(ui, a, p, index) {
                    remove_output(a, index);
                    break;
                }
            }
        });
    if count < crate::features::export::MAX_OUTPUTS {
        ui.horizontal(|ui| {
            if ui
                .button(tr(a, "+ Thêm tệp", "+ Add file"))
                .on_hover_text(tr(a, "Chọn nền tảng cho tệp mới", "Pick a platform"))
                .clicked()
            {
                a.export.editing = count;
                a.export.view = ExportView::Pick;
            }
        });
    }
    if let Some(e) = &a.export.source_error {
        ui.label(RichText::new(e).size(11.).color(p.warning));
    }
}

pub(crate) fn brand(ui: &Ui, p: &theme::Palette, tile: Rect, name: &str) {
    let icon = match name {
        "YouTube" => Icon::BrandYouTube,
        "TikTok" => Icon::BrandTikTok,
        "Instagram" => Icon::BrandInstagram,
        "Facebook" => Icon::BrandFacebook,
        "LinkedIn" => Icon::BrandLinkedIn,
        "X" => Icon::BrandX,
        "Vimeo" => Icon::BrandVimeo,
        "Twitch" => Icon::BrandTwitch,
        _ => Icon::Grid,
    };
    ui.painter()
        .rect_filled(tile, 6, theme::platform_brand(name));
    icon.paint(ui, tile.center(), p.on_accent, tile.width() * 0.72);
}
pub(crate) fn chips(ui: &mut Ui, a: &Ctx, selected: usize) -> Option<usize> {
    let mut clicked = None;
    let p = theme::panels(ui);
    let outputs = &a.prefs.export.draft.outputs;
    let n = outputs.len().max(1) as f32;
    let w = ((ui.available_width() - ui.spacing().item_spacing.x * (n - 1.)) / n).min(165.);
    ui.horizontal(|ui| {
        for (i, o) in outputs.iter().enumerate() {
            let (r, b) = ui.allocate_exact_size(vec2(w, 28.), Sense::click());
            let active = selected == i;
            if active || b.hovered() {
                ui.painter().rect_filled(r, 7, p.tab_active);
            }
            brand(
                ui,
                &p,
                Rect::from_center_size(pos2(r.left() + 14., r.center().y), Vec2::splat(19.)),
                &o.name,
            );
            ui.painter().with_clip_rect(r.shrink(2.)).text(
                pos2(r.left() + 29., r.center().y),
                Align2::LEFT_CENTER,
                &o.name,
                theme::strong(13.),
                if active { p.blue } else { p.text },
            );
            if b.on_hover_text(&o.name).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

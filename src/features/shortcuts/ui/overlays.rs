use super::*;

pub(crate) fn paint_overlays(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let bounds = if a.sc.bounds.is_positive() {
        a.sc.bounds
    } else {
        ui.max_rect()
    };
    let vi = a.prefs.lang == Language::Vi;
    paint_popover(ui, a, p, bounds);
    paint_confirm(ui, a, p, bounds, vi);
    paint_toast(ui, a, p, bounds, vi);
}

fn paint_popover(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, bounds: Rect) {
    if let Some(pop) = a.sc.popover.clone() {
        let anchor =
            a.sc.row_rects
                .iter()
                .find(|(id, _)| *id == pop.row())
                .map(|(_, r)| *r);
        if let Some(anchor) = anchor {
            let width = 272.;
            let estimated = 176.;
            let mut pos = pos2(anchor.right() - width, anchor.bottom() + 6.);
            if pos.y + estimated > bounds.bottom() - 6. {
                pos.y = (anchor.top() - estimated - 6.).max(bounds.top() + 6.);
            }
            pos.x = pos.x.clamp(
                bounds.left() + 6.,
                (bounds.right() - width - 6.).max(bounds.left() + 6.),
            );
            let area = Area::new(eframe::egui::Id::new("sc-pop"))
                .order(Order::Foreground)
                .fixed_pos(pos)
                .constrain_to(bounds);
            area.show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1_f32, p.edge))
                    .corner_radius(12)
                    .inner_margin(11)
                    .show(ui, |ui| {
                        ui.set_width(width - 22.);
                        popover_body(ui, a, p, pop);
                    });
            });
        }
    }
}

fn paint_confirm(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, bounds: Rect, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    if a.sc.confirm_all {
        ui.painter()
            .rect_filled(bounds, 0, p.shadow.gamma_multiply(0.45));
        let area = Area::new(eframe::egui::Id::new("sc-confirm"))
            .order(Order::Foreground)
            .fixed_pos(bounds.center() - vec2(150., 70.))
            .constrain_to(bounds);
        area.show(ui.ctx(), |ui| {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1_f32, p.edge))
                .corner_radius(12)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.set_width(272.);
                    ui.label(
                        RichText::new(tr(
                            "Khôi phục phím tắt mặc định?",
                            "Restore default shortcuts?",
                        ))
                        .font(theme::strong(13.5)),
                    );
                    ui.label(
                        RichText::new(tr(
                            "Các hành động trở về tổ hợp mặc định. Hành động chưa có mặc định sẽ bỏ gán. Nếu tổ hợp mặc định đang bị chiếm, bạn có thể đi tới phím tắt đó để tắt hoặc đổi. Cài đặt khác không đổi.",
                            "Actions return to their default combinations. Actions without a default are cleared. If a default is taken, go to that shortcut to turn it off or change it. Other settings stay unchanged.",
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                    ui.add_space(8.);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let restore = Button::new(
                                RichText::new(tr("Khôi phục", "Restore"))
                                    .size(12.)
                                    .color(p.on_accent),
                            )
                            .fill(p.blue);
                            if ui.add(restore).clicked() {
                                restore_all_now(a);
                            }
                            if ui
                                .button(RichText::new(tr("Hủy", "Cancel")).size(12.))
                                .clicked()
                            {
                                a.sc.confirm_all = false;
                            }
                        });
                    });
                });
        });
    }
}

fn paint_toast(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, bounds: Rect, vi: bool) {
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    if let Some(toast) = a.sc.toast.as_ref() {
        let text = toast_text(a, toast);
        let undo = toast.before.is_some();
        let remaining = toast
            .until
            .saturating_duration_since(Instant::now())
            .as_secs_f32()
            .min(5.);
        let area = Area::new(eframe::egui::Id::new("sc-toast"))
            .order(Order::Foreground)
            .fixed_pos(pos2(bounds.left() + 13., bounds.bottom() - 52.))
            .constrain_to(bounds);
        area.show(ui.ctx(), |ui| {
            Frame::new()
                .fill(p.text)
                .corner_radius(9)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width((bounds.width() - 26.).max(200.));
                    ui.horizontal(|ui| {
                        let undo_w = if undo { 74. } else { 0. };
                        let text_w = (ui.available_width() - undo_w - 6.).max(80.);
                        ui.add_sized(
                            [text_w, 18.],
                            Label::new(RichText::new(text).size(11.5).color(p.surface)).truncate(),
                        );
                        if undo
                            && ui
                                .add(
                                    Button::new(
                                        RichText::new(tr("Hoàn tác", "Undo"))
                                            .size(11.5)
                                            .color(p.blue),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                        {
                            undo_now(a);
                        }
                    });
                    let bar = Rect::from_min_size(
                        pos2(ui.max_rect().left(), ui.max_rect().bottom() - 2.),
                        vec2(ui.max_rect().width() * (remaining / 5.).clamp(0., 1.), 2.),
                    );
                    ui.painter().rect_filled(bar, 1, p.blue);
                });
        });
        crate::ui::repaint::after(ui.ctx(), Duration::from_millis(80));
    }
}

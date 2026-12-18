use super::*;

pub(crate) fn popover_body(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette, pop: Popover) {
    let close = match pop {
        Popover::Conflict {
            id,
            staged,
            other,
            enable,
        } => conflict_popover(ui, a, p, id, staged, other, enable),
        Popover::RestoreConflict { id, staged, other } => {
            restore_popover(ui, a, p, id, staged, other)
        }
        Popover::External {
            id,
            staged,
            retry,
            all,
        } => external_popover(ui, a, p, id, staged, retry, all),
        Popover::Warn {
            id,
            staged,
            problem,
        } => warn_popover(ui, a, p, id, staged, problem),
        Popover::Problem {
            id,
            staged,
            problem,
        } => problem_popover(ui, a, p, id, staged, problem),
    };
    if close {
        a.sc.popover = None;
        a.sc.retry_id = None;
        a.sc.pending_all = false;
    }
}

pub(crate) fn tr(vi: bool, v: &'static str, e: &'static str) -> &'static str {
    if vi {
        v
    } else {
        e
    }
}

fn conflict_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    other: Id,
    enable: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    title(
        ui,
        p,
        tr(vi, "Phím tắt đã được sử dụng", "Shortcut already in use"),
    );
    chips(ui, p, staged);
    ui.label(
        RichText::new(tr(vi, "Đang được gán cho", "Currently assigned to"))
            .size(11.5)
            .color(p.muted),
    );
    ui.add_space(4.);
    who(ui, p, a, other);
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(tr(vi, "Đi tới", "Go to")).size(11.5))
            .clicked()
        {
            goto(a, other);
        }
        if ui
            .add(
                Button::new(
                    RichText::new(tr(vi, "Ghi đè", "Overwrite"))
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            overwrite_now(a, id, other, staged, enable);
        }
        if ui
            .button(RichText::new(tr(vi, "Hủy", "Cancel")).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

fn restore_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    other: Id,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    title(
        ui,
        p,
        tr(vi, "Phím tắt đã được sử dụng", "Shortcut already in use"),
    );
    chips(ui, p, staged);
    ui.label(
        RichText::new(tr(vi, "Đang được gán cho", "Currently assigned to"))
            .size(11.5)
            .color(p.muted),
    );
    ui.add_space(4.);
    who(ui, p, a, other);
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(tr(vi, "Đi tới", "Go to")).size(11.5))
            .clicked()
        {
            goto(a, other);
        }
        if ui
            .add(
                Button::new(
                    RichText::new(tr(vi, "Ghi đè", "Overwrite"))
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            overwrite_now(a, id, other, staged, false);
        }
        if ui
            .button(RichText::new(tr(vi, "Hủy", "Cancel")).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

fn warn_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    problem: Problem,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let mut close = false;
    let heading = match problem {
        Problem::AltGr => tr(vi, "Có thể trùng với AltGr", "May match AltGr"),
        _ => tr(vi, "Cảnh báo phím phổ biến", "Common shortcut"),
    };
    title(ui, p, heading);
    chips(ui, p, staged);
    ui.label(RichText::new(problem.text(vi)).size(11.5).color(p.muted));
    ui.add_space(6.);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(
                Button::new(
                    RichText::new(tr(vi, "Vẫn gán", "Assign anyway"))
                        .size(11.5)
                        .color(p.on_accent),
                )
                .fill(p.blue),
            )
            .clicked()
        {
            assign_now(a, id, staged);
        }
        if ui
            .button(RichText::new(tr(vi, "Chọn phím khác", "Pick another")).size(11.5))
            .clicked()
        {
            a.sc.popover = None;
            start_capture(a, id);
        }
        if ui
            .button(RichText::new(tr(vi, "Hủy", "Cancel")).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

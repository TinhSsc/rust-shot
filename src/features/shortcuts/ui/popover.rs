use super::*;

pub(crate) fn external_message(vi: bool, all: bool) -> &'static str {
    if all {
        tr(
            vi,
            "Khôi phục toàn bộ chưa xong: tổ hợp mặc định này đang bị Windows hoặc ứng dụng khác giữ. Đi tới phím tắt để tắt hoặc đổi, hoặc chọn phím khác.",
            "Restore all is incomplete: this default is held by Windows or another app. Go to the shortcut to turn it off or change it, or pick another key.",
        )
    } else {
        tr(
            vi,
            "Tổ hợp có thể đang được Windows hoặc ứng dụng khác sử dụng.",
            "Windows or another application may already use this combination.",
        )
    }
}

pub(crate) fn external_actions(
    ui: &mut Ui,
    a: &mut Ctx,
    id: Id,
    staged: Binding,
    all: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    let mut close = false;
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new(tr("Đi tới", "Go to")).size(11.5))
            .clicked()
        {
            goto(a, id);
        }
        if ui
            .button(RichText::new(tr("Tắt phím tắt", "Turn off")).size(11.5))
            .clicked()
        {
            a.prefs.shortcuts.get_mut(id).enabled = false;
            a.sc.popover = None;
            if all {
                restore_all_now(a);
            } else {
                a.sc.pending_all = false;
                toast(a, ToastKind::Disabled { id }, None);
                close = true;
            }
        }
        if ui
            .button(RichText::new(tr("Thử lại", "Retry")).size(11.5))
            .clicked()
        {
            a.sc.retry_id = Some(id);
            if all {
                a.sc.pending_all = true;
            }
            assign_now(a, id, staged);
        }
        if ui
            .button(RichText::new(tr("Chọn phím khác", "Pick another")).size(11.5))
            .clicked()
        {
            a.sc.popover = None;
            start_capture(a, id);
            if all {
                a.sc.pending_all = true;
            }
        }
        if ui
            .button(RichText::new(tr("Hủy", "Cancel")).size(11.5))
            .clicked()
        {
            close = true;
        }
    });
    close
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn external_popover(
    ui: &mut Ui,
    a: &mut Ctx,
    p: &theme::Palette,
    id: Id,
    staged: Binding,
    retry: bool,
    all: bool,
) -> bool {
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    title_danger(
        ui,
        p,
        tr(
            "Không thể đăng ký phím tắt này",
            "This shortcut cannot be registered",
        ),
    );
    chips(ui, p, staged);
    ui.label(
        RichText::new(external_message(vi, all))
            .size(11.5)
            .color(p.muted),
    );
    if retry {
        ui.label(
            RichText::new(tr("Vẫn không đăng ký được.", "Still unavailable."))
                .size(11.)
                .color(p.danger),
        );
    }
    ui.add_space(6.);
    external_actions(ui, a, id, staged, all)
}

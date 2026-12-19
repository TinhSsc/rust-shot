use super::*;

pub(crate) fn preview_bg_label(kind: &str, vi: bool) -> &'static str {
    crate::i18n::labels::preview_bg(kind, crate::i18n::Language::from_vi(vi))
}

pub(crate) fn background_for(kind: &str, current: &Background) -> Background {
    match kind {
        "blur" => Background::Blur {
            amount: match current {
                Background::Blur { amount } => *amount,
                _ => 12.,
            },
        },
        "solid" => Background::Solid {
            color: current.solid(),
        },
        "gradient" => Background::Gradient {
            a: [67, 56, 202],
            b: [251, 113, 133],
        },
        "transparent" => Background::Transparent,
        _ => match current {
            Background::Image { path } => Background::Image { path: path.clone() },
            _ => Background::Solid {
                color: current.solid(),
            },
        },
    }
}

pub(crate) fn set_background(
    ed: &mut EditorState,
    bg: Background,
    _a: &Ctx,
    cmd: &mut Option<Action>,
) {
    let mut c = ed.draft.comp();
    let want_image = matches!(bg, Background::Image { .. });
    c.background = bg;
    ed.draft.set_comp(c);
    if want_image {
        *cmd = Some(Action::PickExportBackground(ed.index));
    }
}

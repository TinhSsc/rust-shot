use super::*;
use crate::i18n::Language;

pub(crate) fn frame(
    ctx: &Context,
    state: &mut State,
    events: Vec<Event>,
) -> (FullOutput, Option<Command>) {
    let mut action = None;
    let out = ctx.run(
        RawInput {
            screen_rect: Some(rect(0., 0., 850., 480.)),
            events,
            ..Default::default()
        },
        |ctx| {
            let (w, h) = state.dimensions(ctx, 850.);
            action = render(
                state,
                ctx,
                rect(0., 0., w, HEIGHT),
                (h > 0.).then(|| rect(0., 60., state.panel_width(), h)),
            );
        },
    );
    (out, action)
}

pub(crate) fn click(ctx: &Context, s: &mut State, x: f32) -> Option<Command> {
    click_at(ctx, s, pos2(x, HEIGHT / 2.))
}

pub(crate) fn click_at(ctx: &Context, s: &mut State, pos: Pos2) -> Option<Command> {
    frame(ctx, s, vec![]);
    frame(ctx, s, vec![Event::PointerMoved(pos)]);
    let b = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(ctx, s, vec![b(true)]);
    frame(ctx, s, vec![b(false)]).1
}

pub(crate) fn text_rect(out: &FullOutput, want: &str) -> Rect {
    find_text(out, want).unwrap_or_else(|| panic!("text {want:?} not rendered"))
}

pub(crate) fn find_text(out: &FullOutput, want: &str) -> Option<Rect> {
    for shape in &out.shapes {
        if let Shape::Text(text) = &shape.shape {
            let flat: String = text.galley.rows.iter().map(|r| r.text()).collect();
            if flat == want {
                return Some(text.visual_bounding_rect());
            }
        }
    }
    None
}

pub(crate) fn scroll_until(ctx: &Context, s: &mut State, want: &str) -> Rect {
    frame(ctx, s, vec![Event::PointerMoved(pos2(300., 300.))]);
    for _ in 0..12 {
        let (out, _) = frame(
            ctx,
            s,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., -240.),
                modifiers: Modifiers::NONE,
            }],
        );
        if let Some(rect) = find_text(&out, want) {
            if rect.center().y > 100. && rect.center().y < 430. {
                let mut last = rect;
                for _ in 0..40 {
                    let (out, _) = frame(ctx, s, vec![]);
                    let Some(now) = find_text(&out, want) else {
                        break;
                    };
                    if (now.min - last.min).length() < 0.01 {
                        return now;
                    }
                    last = now;
                }
                return last;
            }
        }
    }
    panic!("text {want:?} not visible after scrolling");
}

pub(crate) fn notice(title: &str, message: &str, error: bool) -> Notice {
    Notice {
        id: 1,
        kind: if error {
            NoticeKind::Warning
        } else {
            NoticeKind::Success
        },
        rows: Vec::new(),
        title: title.into(),
        message: message.into(),
        error,
        path: None,
        image: None,
        created: std::time::Instant::now(),
        remaining: std::time::Duration::from_secs(5),
        total: std::time::Duration::from_secs(5),
        shown: std::time::Duration::ZERO,
        count: 1,
        collapsed: false,
        retry: None,
        copy_failed: false,
        save_failed: false,
        progress: None,
        ffmpeg: false,
        shortcuts: false,
    }
}

pub(crate) fn texts(out: &FullOutput) -> Vec<String> {
    out.shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(
                text.galley
                    .rows
                    .iter()
                    .map(|r| r.text())
                    .collect::<String>(),
            ),
            _ => None,
        })
        .collect()
}

mod anim_skill_tests;
mod animation_tests;
mod capture_tests;
mod multi_region_tests;
mod nav_state_tests;
mod nav_tests;
mod notify_tests;
mod oracle_explore_tests;
mod recording_tests;
mod settings_redesign_tests;
mod settings_search_tests;
mod settings_tests;
mod update_panel_tests;

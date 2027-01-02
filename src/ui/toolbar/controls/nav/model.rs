use super::super::super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui::toolbar) enum NavState {
    Normal,
    Hover,
    Pressed,
    Selected,
    Disabled,
    Loading,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui::toolbar) enum NavTone {
    Neutral,
    Primary,
    Danger,
    Accent,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::ui::toolbar) struct NavVisual {
    pub bg: Color32,
    pub fg: Color32,
    pub icon: Color32,
}

pub(in crate::ui::toolbar) fn resolve_state(
    enabled: bool,
    selected: bool,
    loading: bool,
    error: bool,
    hovered: bool,
    pressed: bool,
) -> NavState {
    if error {
        NavState::Error
    } else if !enabled {
        NavState::Disabled
    } else if loading {
        NavState::Loading
    } else if pressed {
        NavState::Pressed
    } else if selected {
        NavState::Selected
    } else if hovered {
        NavState::Hover
    } else {
        NavState::Normal
    }
}

impl NavState {
    pub(in crate::ui::toolbar) fn resolve(self, p: &theme::Palette, tone: NavTone) -> NavVisual {
        let muted = p.muted.gamma_multiply(0.6);
        let dim_bg = |c: Color32| c.gamma_multiply(0.55);
        let press = |c: Color32| c.lerp_to_gamma(p.text, 0.14);
        let hover = |c: Color32| c.lerp_to_gamma(p.text, 0.09);
        let v = |bg, fg, icon| NavVisual { bg, fg, icon };
        match (tone, self) {
            (_, NavState::Disabled) => {
                let bg = match tone {
                    NavTone::Neutral => Color32::TRANSPARENT,
                    NavTone::Primary | NavTone::Accent => dim_bg(p.well),
                    NavTone::Danger => dim_bg(p.stop_bg),
                };
                v(bg, muted, muted)
            }
            (_, NavState::Error) => v(p.stop_bg, p.danger, p.danger),
            (_, NavState::Loading) => match tone {
                NavTone::Primary | NavTone::Accent => v(p.action, p.on_action, p.on_action),
                _ => v(p.well, p.blue, p.blue),
            },
            (NavTone::Neutral, NavState::Selected) => v(p.tab_active, p.blue, p.blue),
            (NavTone::Neutral, NavState::Pressed) => v(press(p.well), p.blue, p.blue),
            // Hover chỉ nhấn nền nhẹ, giữ màu chữ/icon trung tính để không
            // bị nhầm là nút đang chọn (Selected = nền pill + xanh).
            (NavTone::Neutral, NavState::Hover) => v(p.well, p.text, p.text),
            (NavTone::Neutral, NavState::Normal) => v(Color32::TRANSPARENT, p.text, p.text),
            (NavTone::Primary, NavState::Selected) => v(p.action, p.on_action, p.on_action),
            (NavTone::Primary, NavState::Pressed) => v(press(p.action), p.on_action, p.on_action),
            (NavTone::Primary, NavState::Hover) => v(hover(p.action), p.on_action, p.on_action),
            (NavTone::Primary, NavState::Normal) => v(p.well, p.text, p.text),
            (NavTone::Danger, NavState::Selected) => v(p.danger, p.on_danger, p.on_danger),
            (NavTone::Danger, NavState::Pressed) => v(press(p.stop_bg), p.danger, p.danger),
            (NavTone::Danger, NavState::Hover) => v(hover(p.stop_bg), p.danger, p.danger),
            (NavTone::Danger, NavState::Normal) => v(p.stop_bg, p.danger, p.danger),
            (NavTone::Accent, NavState::Selected | NavState::Normal) => {
                v(p.action, p.on_action, p.on_action)
            }
            (NavTone::Accent, NavState::Pressed) => v(press(p.action), p.on_action, p.on_action),
            (NavTone::Accent, NavState::Hover) => v(hover(p.action), p.on_action, p.on_action),
        }
    }
}

pub(in crate::ui::toolbar) fn mic_icon(on: bool, available: bool, error: bool) -> Icon {
    if error {
        Icon::Warning
    } else if !available || !on {
        Icon::MicOff
    } else {
        Icon::Mic
    }
}

pub(in crate::ui::toolbar) fn system_icon(on: bool, available: bool, error: bool) -> Icon {
    if error {
        Icon::Warning
    } else if !available || !on {
        Icon::VolumeOff
    } else {
        Icon::Volume
    }
}

fn error_tip(base: &str, reason: Option<&str>) -> String {
    match reason.map(str::trim).filter(|r| !r.is_empty()) {
        Some(reason) => format!("{base}: {reason}"),
        None => base.to_owned(),
    }
}

pub(in crate::ui::toolbar) fn mic_tip(
    t: &crate::i18n::Text,
    on: bool,
    available: bool,
    error: bool,
    reason: Option<&str>,
) -> String {
    if error {
        error_tip(t.mic_error, reason)
    } else if !available {
        t.mic_unavailable.to_owned()
    } else if on {
        t.mic_turn_off.to_owned()
    } else {
        t.mic_turn_on.to_owned()
    }
}

pub(in crate::ui::toolbar) fn system_tip(
    t: &crate::i18n::Text,
    on: bool,
    available: bool,
    error: bool,
    reason: Option<&str>,
) -> String {
    if error {
        error_tip(t.system_error, reason)
    } else if !available {
        t.system_unavailable.to_owned()
    } else if on {
        t.system_turn_off.to_owned()
    } else {
        t.system_turn_on.to_owned()
    }
}

pub(in crate::ui::toolbar) fn scope_icon(a: &State) -> Icon {
    if a.multi_region() && a.sources.len() > 1 {
        return Icon::Monitors;
    }
    match a.scope_kind {
        ScopeKind::Window => Icon::Window,
        ScopeKind::Screen => Icon::Monitors,
        ScopeKind::Monitor => Icon::Monitor,
        ScopeKind::Recent => Icon::History,
        ScopeKind::Region => Icon::Maximize,
    }
}

pub(in crate::ui::toolbar) fn scope_label(a: &State, t: &crate::i18n::Text) -> String {
    if a.multi_region() && a.sources.len() > 1 {
        return t.scope_multi.to_owned();
    }
    match a.scope_kind {
        ScopeKind::Region => t.flow_short.to_owned(),
        ScopeKind::Window => t.scope_window.to_owned(),
        ScopeKind::Screen => t.screen.to_owned(),
        ScopeKind::Monitor => t.scope_monitor.to_owned(),
        ScopeKind::Recent => match crate::ui::toolbar::panels::recent_area(a) {
            Some(r) => crate::ui::toolbar::panels::area_description(r, t),
            None => t.recent.to_owned(),
        },
    }
}

pub(in crate::ui::toolbar) fn scope_tip(a: &State, t: &crate::i18n::Text) -> String {
    let source = scope_label(a, t);
    let detailed = a.scope_kind == ScopeKind::Recent && !(a.multi_region() && a.sources.len() > 1);
    match a.bar_source() {
        Some(r) if !detailed => format!("{source} · {}×{} · {}", r.w, r.h, t.scope_choose),
        _ => format!("{source} · {}", t.scope_choose),
    }
}

pub(in crate::ui::toolbar) fn shortcut_suffix(a: &State, id: crate::core::shortcuts::Id) -> String {
    if !a.prefs.shortcuts.get(id).enabled {
        return String::new();
    }
    match a.prefs.shortcuts.binding(id) {
        Some(binding) => format!(" · {}", binding.text()),
        None => String::new(),
    }
}

pub(in crate::ui::toolbar) fn reset_tip(t: &crate::i18n::Text, ready: bool) -> String {
    if ready {
        t.reset.to_owned()
    } else {
        t.reset_needs_region.to_owned()
    }
}

pub(in crate::ui::toolbar) fn fold_tip(
    t: &crate::i18n::Text,
    folded: bool,
    enabled: bool,
) -> String {
    if !enabled {
        t.fold_locked.to_owned()
    } else if folded {
        t.expand.to_owned()
    } else {
        t.collapse.to_owned()
    }
}

/// Measured width of a scope label at its real font metrics; callers size the
/// pill to fit so labels are never truncated mid-glyph.
pub(in crate::ui::toolbar) fn scope_label_width(ui: &Ui, label: &str, c: Color32) -> f32 {
    let job =
        eframe::egui::text::LayoutJob::simple_singleline(label.to_owned(), theme::strong(13.), c);
    ui.painter().layout_job(job).size().x
}

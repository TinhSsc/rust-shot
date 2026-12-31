use super::*;

pub fn action_name_label(id: Id, vi: bool) -> &'static str {
    crate::core::shortcuts::labels::action_name(id, crate::i18n::Language::from_vi(vi))
}

pub fn action_name(a: &Ctx, id: Id) -> &'static str {
    action_name_label(id, a.prefs.lang == Language::Vi)
}

pub fn action_icon(id: Id) -> Icon {
    match id {
        Id::Shot => Icon::Camera,
        Id::Record => Icon::Video,
        Id::Pause => Icon::Pause,
        Id::Stop => Icon::Stop,
        Id::Show => Icon::Monitor,
        Id::AddSession => Icon::Plus,
        Id::ToggleShow => Icon::Maximize,
        Id::Collapse => Icon::ChevronLeft,
        Id::Expand => Icon::ChevronRight,
    }
}

pub(crate) use crate::i18n::fold;

pub(crate) fn search_text(id: Id, b: Option<Binding>) -> String {
    let mut text = String::new();
    text.push_str(action_name_label(id, true));
    text.push(' ');
    text.push_str(action_name_label(id, false));
    if let Some(b) = b {
        text.push(' ');
        text.push_str(&b.text());
        text.push(' ');
        text.push_str(&b.canonical());
        text.push(' ');
        text.push_str(&b.canonical().replace('+', " "));
        text.push(' ');
        text.push_str(&sc::key_label(b.key));
    }
    fold(&text)
}

pub fn visible(a: &Ctx, id: Id) -> bool {
    let s = &a.prefs.shortcuts;
    let item = s.get(id);
    if a.sc.filter == ScFilter::Bound && item.key.is_none() {
        return false;
    }
    if a.sc.filter == ScFilter::Unbound && item.key.is_some() {
        return false;
    }
    if a.sc.filter == ScFilter::Disabled && item.enabled {
        return false;
    }
    if a.sc.filter == ScFilter::Error && a.sc_errors[id.index()].is_none() {
        return false;
    }
    if a.sc.filter == ScFilter::Conflict && !conflict::conflicting(s).contains(&id) {
        return false;
    }
    if a.sc.filter == ScFilter::Changed && s.is_default(id) {
        return false;
    }
    let raw = a.sc.search.trim();
    raw.is_empty() || search_text(id, item.binding()).contains(&fold(raw))
}

pub fn conflict_count(a: &Ctx) -> usize {
    conflict::conflicting(&a.prefs.shortcuts).len() / 2
}

pub fn registration_error(a: &Ctx, id: Id) -> Option<String> {
    use crate::platform::hotkeys::Failure;
    a.sc_errors[id.index()]
        .as_ref()
        .map(|failure| match failure {
            Failure::Taken(_) => a.prefs.lang.text().register_blocked.to_owned(),
            Failure::Unsupported(_) => a.prefs.lang.text().key_unsupported.to_owned(),
            Failure::Other(_, message) => message.clone(),
        })
}

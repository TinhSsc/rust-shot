pub(crate) use super::panels::{collapsing, combo};
use super::*;

mod search;
mod show;
pub(crate) use search::{search_hits, search_hits_cached};
pub(crate) use show::file_count;
pub(super) use show::show;

pub const PAGE_COUNT: usize = 7;
pub const PAGE_NOTIFICATIONS: usize = 5;
pub const PAGE_ABOUT: usize = 6;

#[derive(Clone)]
struct GroupItemsCache {
    lang: Language,
    items: Vec<(Icon, String)>,
}

pub(super) fn group_items_cached(ui: &Ui, lang: Language) -> Vec<(Icon, String)> {
    let id = Id::new("settings-group-items");
    if let Some(c) = ui.data(|d| d.get_temp::<GroupItemsCache>(id)) {
        if c.lang == lang {
            return c.items;
        }
    }
    let t = lang.text();
    let items = vec![
        (Icon::Sliders, t.general.into()),
        (Icon::Camera, t.photo_2.into()),
        (Icon::Video, t.record_video.into()),
        (Icon::Folder, t.storage.into()),
        (Icon::Keyboard, t.keys_short.into()),
        (Icon::Bell, t.sec_notifications.into()),
        (Icon::Info, t.about.into()),
    ];
    ui.data_mut(|d| {
        d.insert_temp(
            id,
            GroupItemsCache {
                lang,
                items: items.clone(),
            },
        )
    });
    items
}

pub(super) fn group_label(page: usize, vi: bool) -> &'static str {
    let t = crate::i18n::text(vi);
    match page {
        0 => t.general,
        1 => t.photo_2,
        2 => t.record_video,
        3 => t.storage,
        4 => t.shortcuts,
        PAGE_NOTIFICATIONS => t.sec_notifications,
        PAGE_ABOUT => t.about,
        _ => t.general,
    }
}

pub(crate) use crate::i18n::fold;

const SCROLL_ID: &str = "settings-scroll-anchor";

pub(crate) fn arm_scroll(ui: &mut Ui, jump: Option<SettingsJump>) {
    let id = Id::new(SCROLL_ID);
    match jump {
        Some(jump) => ui.data_mut(|d| d.insert_temp(id, jump)),
        None => ui.data_mut(|d| d.remove::<SettingsJump>(id)),
    }
}

fn take_scroll_target(ui: &mut Ui, anchor: &'static str) -> bool {
    let id = Id::new(SCROLL_ID);
    let matched = ui
        .data(|d| d.get_temp::<SettingsJump>(id))
        .is_some_and(|jump| jump.anchor == anchor);
    if matched {
        ui.data_mut(|d| d.remove::<SettingsJump>(id));
    }
    matched
}

pub(crate) fn scroll_target(ui: &mut Ui, anchor: &'static str, rect: Rect) {
    if take_scroll_target(ui, anchor) {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}

fn anchor_align<R>(
    ui: &mut Ui,
    anchor: &'static str,
    align: Align,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let r = ui.scope(add);
    if take_scroll_target(ui, anchor) {
        ui.scroll_to_rect(r.response.rect, Some(align));
    }
    r.inner
}

pub(crate) fn anchor<R>(ui: &mut Ui, anchor: &'static str, add: impl FnOnce(&mut Ui) -> R) -> R {
    anchor_align(ui, anchor, Align::Center, add)
}

pub(crate) fn anchor_top<R>(
    ui: &mut Ui,
    anchor: &'static str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    anchor_align(ui, anchor, Align::Min, add)
}

pub(super) fn slider<T: emath::Numeric>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    unit: &str,
) {
    ui.horizontal(|ui| {
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(theme::slider(Slider::new(value, range).suffix(unit)));
        });
    });
}

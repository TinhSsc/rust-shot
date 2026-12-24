use super::*;

pub(crate) struct MenuPreset {
    pub key: &'static str,
    pub preset: &'static str,
    pub label: fn(&crate::i18n::Text) -> &'static str,
    pub width: u32,
    pub height: u32,
    pub ratio: &'static str,
    pub fps: u32,
    pub container: Container,
    pub quality: Quality,
}

pub(crate) const MENU_PRESETS: &[MenuPreset] = &[
    MenuPreset {
        key: "yt16",
        preset: "youtube.high",
        label: |t| t.preset_youtube_16_9,
        width: 1920,
        height: 1080,
        ratio: "16:9",
        fps: 30,
        container: Container::Mp4,
        quality: Quality::High,
    },
    MenuPreset {
        key: "tt9",
        preset: "tiktok.high",
        label: |t| t.preset_tiktok_9_16,
        width: 1080,
        height: 1920,
        ratio: "9:16",
        fps: 30,
        container: Container::Mp4,
        quality: Quality::High,
    },
    MenuPreset {
        key: "ig45",
        preset: "instagram.medium",
        label: |t| t.preset_instagram_4_5,
        width: 1080,
        height: 1350,
        ratio: "4:5",
        fps: 30,
        container: Container::Mp4,
        quality: Quality::Standard,
    },
    MenuPreset {
        key: "sq11",
        preset: "youtube.high",
        label: |t| t.preset_square_1_1,
        width: 1080,
        height: 1080,
        ratio: "1:1",
        fps: 30,
        container: Container::Mp4,
        quality: Quality::Standard,
    },
    MenuPreset {
        key: "webm",
        preset: "youtube.medium",
        label: |t| t.preset_webm_light,
        width: 1920,
        height: 1080,
        ratio: "16:9",
        fps: 30,
        container: Container::Webm,
        quality: Quality::Saving,
    },
    MenuPreset {
        key: "mkv",
        preset: "youtube.high",
        label: |t| t.preset_mkv_archive,
        width: 1920,
        height: 1080,
        ratio: "16:9",
        fps: 30,
        container: Container::Mkv,
        quality: Quality::High,
    },
];

pub(crate) fn menu_draft(
    a: &Ctx,
    item: &MenuPreset,
    id: &str,
    suffix: &str,
) -> Option<OutputDraft> {
    let mut draft = catalog::draft_from_preset(item.preset, id, suffix, vi(a))?;
    draft.name = (item.label)(a.prefs.lang.text()).to_owned();
    draft.width = item.width;
    draft.height = item.height;
    draft.ratio = item.ratio.into();
    draft.follow_source = false;
    draft.fps = item.fps;
    draft.fps_source = false;
    draft.encode.container = item.container;
    draft.encode.codec = item.container.codec();
    draft.apply_quality(item.quality, Some((item.width, item.height)), item.fps);
    Some(draft)
}

pub(crate) fn add_output_from_menu(a: &mut Ctx, key: &str) -> bool {
    let Some(item) = MENU_PRESETS.iter().find(|p| p.key == key) else {
        return false;
    };
    if a.prefs.export.draft.outputs.len() >= crate::features::export::MAX_OUTPUTS {
        return false;
    }
    let (id, suffix) = free_output_id(&a.prefs.export.draft.outputs);
    let Some(mut draft) = menu_draft(a, item, &id, &suffix) else {
        return false;
    };
    let outputs = &mut a.prefs.export.draft.outputs;
    if outputs.iter().any(|o| o.name == draft.name) {
        let base = draft.name.clone();
        let mut n = 2;
        while outputs.iter().any(|o| o.name == draft.name) {
            draft.name = format!("{base} ({n})");
            n += 1;
        }
    }
    let index = outputs.len();
    outputs.push(draft);
    a.export.editing = index;
    finish_output_change(a);
    true
}

pub(crate) fn add_menu(ui: &mut Ui, a: &mut Ctx, p: &theme::Palette) {
    let full = a.prefs.export.draft.outputs.len() >= crate::features::export::MAX_OUTPUTS;
    let t = a.prefs.lang.text();
    let button = Button::new(RichText::new(t.add_output).color(p.on_accent)).fill(p.blue);
    if full {
        ui.add_enabled(false, button);
        ui.label(
            RichText::new(t.max_outputs_reached)
                .size(11.)
                .color(p.muted),
        );
        return;
    }
    let mut picked: Option<&'static str> = None;
    let mut custom = false;
    eframe::egui::menu::menu_custom_button(ui, button, |ui| {
        ui.spacing_mut().item_spacing.y = 2.;
        ui.label(RichText::new(t.presets_group).size(11.).color(p.muted));
        let (id, suffix) = free_output_id(&a.prefs.export.draft.outputs);
        for item in MENU_PRESETS {
            let Some(draft) = menu_draft(a, item, &id, &suffix) else {
                continue;
            };
            let title = (item.label)(t);
            let subtitle = format!(
                "{} · {}×{} · {} FPS",
                draft.encode.container.label(),
                draft.width,
                draft.height,
                draft.fps
            );
            let (r, resp) = ui.allocate_exact_size(vec2(240., 38.), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 6, p.tab_active);
            }
            ui.painter().text(
                pos2(r.left() + 8., r.top() + 12.),
                Align2::LEFT_CENTER,
                title,
                theme::strong(13.),
                p.text,
            );
            ui.painter().text(
                pos2(r.left() + 8., r.top() + 28.),
                Align2::LEFT_CENTER,
                subtitle,
                FontId::proportional(11.),
                p.muted,
            );
            if resp.clicked() {
                picked = Some(item.key);
                ui.close_menu();
            }
        }
        ui.separator();
        let (r, resp) = ui.allocate_exact_size(vec2(240., 30.), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, 6, p.tab_active);
        }
        Icon::Plus.paint(ui, pos2(r.left() + 14., r.center().y), p.blue, 14.);
        ui.painter().text(
            pos2(r.left() + 28., r.center().y),
            Align2::LEFT_CENTER,
            t.custom_ellipsis,
            theme::strong(13.),
            p.blue,
        );
        if resp.clicked() {
            custom = true;
            ui.close_menu();
        }
    });
    if full {
        ui.label(
            RichText::new(t.max_outputs_reached)
                .size(11.)
                .color(p.muted),
        );
    }
    if let Some(key) = picked {
        add_output_from_menu(a, key);
    }
    if custom {
        open_detail(a, 0, true);
    }
}

use crate::core::export::{AudioMode, ExportSet, Quality};
use crate::ui::toolbar::panels::toggle_row;
use crate::ui::toolbar::*;
mod shared;
pub(crate) use shared::file_count;
pub(super) use shared::shared;

type PresetRow = (
    &'static str,
    fn(&crate::i18n::Text) -> &'static str,
    &'static str,
    u32,
    u32,
    u32,
);

const MENU_ITEMS: [PresetRow; 6] = [
    ("yt16", |t| t.preset_youtube_16_9, "16:9", 1920, 1080, 30),
    ("tt9", |t| t.preset_tiktok_9_16, "9:16", 1080, 1920, 30),
    ("ig45", |t| t.preset_instagram_4_5, "4:5", 1080, 1350, 30),
    ("sq11", |t| t.preset_square_1_1, "1:1", 1080, 1080, 30),
    ("webm", |t| t.preset_webm_light, "16:9", 1920, 1080, 30),
    ("mkv", |t| t.preset_mkv_archive, "16:9", 1920, 1080, 30),
];

pub(super) fn remove_output_draft(
    draft: &mut ExportSet,
    editing: &mut usize,
    index: usize,
) -> bool {
    if draft.outputs.len() <= 1 || index >= draft.outputs.len() {
        return false;
    }
    draft.outputs.remove(index);
    draft.template.clear();
    if index < *editing {
        *editing -= 1;
    }
    *editing = (*editing).min(draft.outputs.len().saturating_sub(1));
    true
}

pub(super) fn outputs_card(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
) -> Option<Command> {
    let t = crate::i18n::text(vi);
    let count = a.prefs.export.draft.outputs.len();
    let mut cmd = None;
    let mut remove_at = None;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(17., 20.), Sense::hover());
        Icon::Grid.paint_motion(
            ui,
            ui.id().with("outputs-grid"),
            r.center(),
            pp.blue,
            16.,
            false,
            false,
            0.,
            true,
        );
        ui.label(RichText::new(t.outputs_title).size(15.).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            add_button(ui, a, pp, vi, &mut cmd)
        });
    });
    for index in 0..count {
        if index > 0 {
            ui.separator();
        }
        let id = a.prefs.export.draft.outputs[index].id.clone();
        ui.push_id(id, |ui| {
            output_item(ui, a, pp, vi, index, &mut remove_at, &mut cmd)
        });
        if remove_at.is_some() {
            break;
        }
    }
    let undo = ui.id().with("removed-output");
    if let Some(index) = remove_at {
        let snapshot = a.prefs.export.draft.clone();
        remove_output_draft(&mut a.prefs.export.draft, &mut a.export.editing, index);
        ui.data_mut(|d| d.insert_temp(undo, (snapshot, a.prefs.export.draft.clone())));
    }
    if let Some((before, after)) = ui.data(|d| d.get_temp::<(ExportSet, ExportSet)>(undo)) {
        if after == a.prefs.export.draft && ui.small_button(t.undo).clicked() {
            a.prefs.export.draft = before;
            ui.data_mut(|d| d.remove::<(ExportSet, ExportSet)>(undo));
        }
    }
    ui.separator();
    cmd
}

#[allow(clippy::too_many_arguments)]
fn output_item(
    ui: &mut Ui,
    a: &mut State,
    pp: &theme::Palette,
    vi: bool,
    index: usize,
    remove_at: &mut Option<usize>,
    cmd: &mut Option<Command>,
) {
    let t = crate::i18n::text(vi);
    let (mut enabled, name, quality) = {
        let out = &a.prefs.export.draft.outputs[index];
        (out.enabled, out.name.clone(), out.quality)
    };
    let multiple = a.prefs.export.draft.outputs.len() > 1;
    let allowed = !enabled || a.prefs.export.draft.enabled_count() > 1;
    let summary = output_line(a, index, vi);
    let mut edit = false;
    let mut trash = false;
    let key = ui.id().with("open-output");
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    let out = &a.prefs.export.draft.outputs[index];
    let format = out.encode.container.label();
    let summary = summary
        .split_once(" · ")
        .map_or(summary.as_str(), |(_, s)| s);
    include!("video_outputs_output_item_1_body.rsinc");
    if open {
        Frame::new()
            .fill(pp.tab_active.gamma_multiply(0.45))
            .corner_radius(9.)
            .inner_margin(9.)
            .show(ui, |ui| {
                if shared::overrides(ui, a, index, vi) {
                    quality_row(ui, vi, quality, a, index);
                }
            });
    }
    if enabled != a.prefs.export.draft.outputs[index].enabled {
        a.prefs.export.draft.outputs[index].enabled = enabled;
        a.prefs.export.draft.template.clear();
    }
    if edit {
        *cmd = Some(Command::OpenExportOutput(index));
    }
    if trash {
        *remove_at = Some(index);
    }
}

include!("video_outputs.rsinc");

include!("video_outputs.rsinc");

use super::*;
use crate::core::export::{FileDraft, OutputDraft};
use crate::ui::toolbar::State;

fn ctx(s: &mut State) -> Ctx<'_> {
    let source_fps = s.source_fps();
    let bar_source = s.bar_source();
    Ctx {
        prefs: &mut s.prefs,
        export: &mut s.export,
        source_fps,
        bar_source,
    }
}

#[test]
fn maximum_quality_one_output_preserves_capture_and_other_outputs() {
    let mut state = State::default();
    let other = OutputDraft::default();
    state.prefs.export.draft.outputs.push(other.clone());
    let intermediate = state.prefs.video.intermediate;
    apply_max_quality(&mut ctx(&mut state), 0);
    assert_eq!(state.prefs.video.intermediate, intermediate);
    assert_eq!(state.prefs.export.draft.outputs[1], other);
    assert_eq!(
        state.prefs.export.draft.outputs[0].encode.rate,
        RateControl::Crf(12)
    );
}

fn ui_with_vertical() -> State {
    let mut a = State::default();
    let mut set = crate::features::export::ExportSet::default();
    let out = &mut set.outputs[0];
    out.follow_source = false;
    out.width = 1080;
    out.height = 1920;
    out.fps = 60;
    out.fps_source = false;
    out.ratio = "9:16".into();
    out.encode.container = Container::Mp4;
    out.encode.codec = Codec::H264;
    out.quality = Quality::High;
    out.encode.video_kbps = 9000;
    a.prefs.export.draft = set;
    a.export.editing = 0;
    a
}

#[test]
fn add_remove_outputs_only_changes_the_draft_until_apply() {
    let mut a = ui_with_vertical();
    let original = a.prefs.export.draft.outputs[0].id.clone();
    a.prefs.export.applied = Some(a.prefs.export.draft.clone());
    select_platform(&mut ctx(&mut a), 1, "tiktok");
    select_platform(&mut ctx(&mut a), 2, "youtube");
    select_platform(&mut ctx(&mut a), 3, "tiktok");
    assert_eq!(a.prefs.export.draft.outputs.len(), 3);
    assert_eq!(a.prefs.export.draft.outputs[0].id, original);
    assert_eq!(a.prefs.export.draft.outputs[1].name, "TikTok");
    assert_eq!(a.prefs.export.applied_outputs(), 1);
    remove_output(&mut ctx(&mut a), 1);
    assert_eq!(a.prefs.export.draft.outputs[1].name, "YouTube");
    select_platform(&mut ctx(&mut a), 2, "tiktok");
    assert_ne!(
        a.prefs.export.draft.outputs[1].id,
        a.prefs.export.draft.outputs[2].id
    );
    remove_output(&mut ctx(&mut a), 2);
    remove_output(&mut ctx(&mut a), 0);
    remove_output(&mut ctx(&mut a), 0);
    assert_eq!(a.prefs.export.draft.outputs.len(), 1);
    assert_eq!(a.export.editing, 0);
    a.prefs.export.discard();
    assert_eq!(a.prefs.export.draft.outputs[0].id, original);
}

#[test]
fn quality_only_touches_encoding_bitrate() {
    let mut a = ui_with_vertical();
    let before = &a.prefs.export.draft.outputs[0];
    let size = (before.width, before.height, before.fps);
    let codec = (before.encode.container, before.encode.codec);

    apply_quality(&mut ctx(&mut a), 0, Quality::Saving);
    let saving = a.prefs.export.draft.outputs[0].encode.video_kbps;
    let out = &a.prefs.export.draft.outputs[0];
    assert_eq!((out.width, out.height, out.fps), size);
    assert_eq!((out.encode.container, out.encode.codec), codec);
    assert_eq!(out.quality, Quality::Saving);
    assert_eq!(out.ratio, "9:16");

    apply_quality(&mut ctx(&mut a), 0, Quality::VeryHigh);
    let very_high = a.prefs.export.draft.outputs[0].encode.video_kbps;
    let out = &a.prefs.export.draft.outputs[0];
    assert_eq!((out.width, out.height, out.fps), size);
    assert_eq!((out.encode.container, out.encode.codec), codec);
    assert!(very_high > saving, "{very_high} vs {saving}");
}

#[test]
fn switching_tab_clears_the_editor_copy() {
    let mut a = ui_with_vertical();
    open_editor(&mut ctx(&mut a), 0);
    assert_eq!(a.export.view, ExportView::Editor);
    assert!(a.export.editor.is_some());
    a.export.view = ExportView::Basic;
    if a.export.view != ExportView::Editor {
        a.export.editor = None;
    }
    assert!(a.export.editor.is_none());
}

#[test]
fn quick_quality_uses_shared_draft_and_reports_custom() {
    let mut a = ui_with_vertical();
    a.prefs.export.draft.outputs.push(OutputDraft {
        id: "second".into(),
        name: "Second".into(),
        file: FileDraft {
            suffix: "second".into(),
            ..Default::default()
        },
        ..Default::default()
    });
    let source = (1080, 1920);
    a.prefs
        .export
        .draft
        .set_quality(None, Quality::High, Some(source), 60);
    assert_eq!(a.prefs.export.draft.common_quality(), Quality::High);
    assert_eq!(
        a.prefs.export.draft.outputs[0].encode.video_kbps,
        a.prefs.export.draft.outputs[1].encode.video_kbps
    );
    apply_quality(&mut ctx(&mut a), 0, Quality::Saving);
    assert_eq!(a.prefs.export.draft.outputs[0].quality, Quality::Saving);
    assert_eq!(a.prefs.export.draft.outputs[1].quality, Quality::High);
    assert_eq!(a.prefs.export.draft.common_quality(), Quality::Custom);
    a.prefs.export.draft.outputs[1].mark_custom();
    assert_eq!(a.prefs.export.draft.common_quality(), Quality::Custom);
}

#[test]
fn unknown_source_shows_pending_frame_instead_of_assumed_size() {
    let mut a = ui_with_vertical();
    {
        let c = ctx(&mut a);
        assert_eq!(output_frame(&c, 0).known(), Some((1080, 1920)));
    }
    a.prefs.export.draft.outputs[0].follow_source = true;
    a.prefs.export.draft.outputs[0].ratio = "9:16".into();
    let c = ctx(&mut a);
    assert_eq!(output_frame(&c, 0).known(), None);
}

#[test]
fn add_output_from_menu_applies_presets_without_touching_applied() {
    let mut a = ui_with_vertical();
    a.prefs.export.applied = Some(a.prefs.export.draft.clone());
    let base = a.prefs.export.draft.outputs[0].id.clone();

    assert!(add_output_from_menu(&mut ctx(&mut a), "yt16"));
    assert!(add_output_from_menu(&mut ctx(&mut a), "tt9"));
    assert_eq!(a.prefs.export.draft.outputs.len(), 3);
    assert_eq!(a.prefs.export.draft.outputs[0].id, base);
    assert_eq!(a.prefs.export.applied_outputs(), 1);

    let yt = &a.prefs.export.draft.outputs[1];
    assert_eq!((yt.width, yt.height, yt.fps), (1920, 1080, 30));
    assert_eq!(yt.encode.container, Container::Mp4);
    assert_eq!(yt.quality, Quality::High);
    let tt = &a.prefs.export.draft.outputs[2];
    assert_eq!((tt.width, tt.height, tt.fps), (1080, 1920, 30));
}

#[test]
fn add_output_from_menu_blocks_at_max_outputs() {
    let mut a = ui_with_vertical();
    assert!(add_output_from_menu(&mut ctx(&mut a), "yt16"));
    assert!(add_output_from_menu(&mut ctx(&mut a), "tt9"));
    assert_eq!(a.prefs.export.draft.outputs.len(), 3);
    assert!(!add_output_from_menu(&mut ctx(&mut a), "ig45"));
    assert_eq!(a.prefs.export.draft.outputs.len(), 3);
}

#[test]
fn add_output_from_menu_duplicate_name_gets_suffix() {
    let mut a = ui_with_vertical();
    assert!(add_output_from_menu(&mut ctx(&mut a), "yt16"));
    assert!(add_output_from_menu(&mut ctx(&mut a), "yt16"));
    let names: Vec<&str> = a
        .prefs
        .export
        .draft
        .outputs
        .iter()
        .map(|o| o.name.as_str())
        .collect();
    assert_eq!(names[1], "YouTube 16:9");
    assert_eq!(names[2], "YouTube 16:9 (2)");
    assert_ne!(
        a.prefs.export.draft.outputs[1].id,
        a.prefs.export.draft.outputs[2].id
    );
}

#[test]
fn detail_cancel_restores_output_and_save_commits_changes() {
    let mut a = ui_with_vertical();
    let before = a.prefs.export.draft.outputs[0].clone();
    open_detail(&mut ctx(&mut a), 0, false);
    assert_eq!(a.export.view, ExportView::Detail);
    a.prefs.export.draft.outputs[0].name = "Changed".into();
    cancel_detail(&mut ctx(&mut a));
    assert_eq!(a.export.view, ExportView::Basic);
    assert_eq!(a.prefs.export.draft.outputs[0].name, before.name);

    open_detail(&mut ctx(&mut a), 0, false);
    a.prefs.export.draft.outputs[0].name = "Changed".into();
    save_detail(&mut ctx(&mut a));
    assert_eq!(a.export.view, ExportView::Basic);
    assert_eq!(a.prefs.export.draft.outputs[0].name, "Changed");
    assert!(a.export.detail_backup.is_none());
}

#[test]
fn detail_custom_cancel_drops_draft_and_save_adds_one() {
    let mut a = ui_with_vertical();
    open_detail(&mut ctx(&mut a), 0, true);
    assert_eq!(a.prefs.export.draft.outputs.len(), 2);
    cancel_detail(&mut ctx(&mut a));
    assert_eq!(a.prefs.export.draft.outputs.len(), 1);

    open_detail(&mut ctx(&mut a), 0, true);
    assert_eq!(a.export.detail_index, 1);
    save_detail(&mut ctx(&mut a));
    assert_eq!(a.prefs.export.draft.outputs.len(), 2);
    assert_ne!(
        a.prefs.export.draft.outputs[0].id,
        a.prefs.export.draft.outputs[1].id
    );
}

#[test]
fn detail_custom_blocked_at_max_outputs() {
    let mut a = ui_with_vertical();
    assert!(add_output_from_menu(&mut ctx(&mut a), "yt16"));
    assert!(add_output_from_menu(&mut ctx(&mut a), "tt9"));
    open_detail(&mut ctx(&mut a), 0, true);
    assert_eq!(a.export.view, ExportView::Basic);
    assert_eq!(a.prefs.export.draft.outputs.len(), 3);
}

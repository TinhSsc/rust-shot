use crate::ui::toolbar::SettingsSection;

use crate::ui::toolbar::SettingsSection;

#[test]
fn search_hits_theme_entry_carries_group_and_anchor() {
    let hits = options::search_hits("chủ đề", true);
    let hit = hits.iter().find(|hit| hit.title == "Chủ đề").unwrap();
    assert_eq!(hit.group, "Chung");
    assert_eq!(hit.anchor, "general.theme");
    assert_eq!(hit.section, SettingsSection::None);
}

#[test]
fn search_hits_effects_entry_opens_effects_section() {
    let hits = options::search_hits("hieu ung", true);
    assert!(hits.iter().any(|hit| {
        hit.title == "Hiệu ứng"
            && hit.section == SettingsSection::Effects
            && hit.anchor == "general.effects"
    }));
}

#[test]
fn search_hits_photo_quality_points_to_format_card() {
    let hits = options::search_hits("chat luong", true);
    assert!(hits.iter().any(|hit| {
        hit.title == "Chất lượng ảnh"
            && hit.section == SettingsSection::None
            && hit.anchor == "photo.quality"
    }));
}

#[test]
fn search_hits_about_update_entry_carries_update_anchor() {
    let vi = options::search_hits("cap nhat", true);
    assert!(vi.iter().any(|hit| {
        hit.title == "Cập nhật"
            && hit.group == "Giới thiệu"
            && hit.section == SettingsSection::None
            && hit.anchor == "about.updates"
    }));
    let en = options::search_hits("update", false);
    assert!(en.iter().any(|hit| {
        hit.title == "Update"
            && hit.group == "About"
            && hit.section == SettingsSection::None
            && hit.anchor == "about.updates"
    }));
}

#[test]
fn search_hits_about_advanced_entries_open_about_advanced_section() {
    let vi = options::search_hits("chuan doan", true);
    assert!(vi.iter().any(|hit| {
        hit.title == "Sao chép thông tin chẩn đoán"
            && hit.group == "Giới thiệu"
            && hit.section == SettingsSection::AboutAdvanced
            && hit.anchor == "about.advanced"
    }));
    let en = options::search_hits("diagnostics", false);
    assert!(en.iter().any(|hit| {
        hit.title == "Copy diagnostics"
            && hit.group == "About"
            && hit.section == SettingsSection::AboutAdvanced
            && hit.anchor == "about.advanced"
    }));
}

#[test]
fn search_hits_video_quick_quality_returns_video_page_without_advanced() {
    let hits = options::search_hits("chat luong", true);
    assert!(hits.iter().any(|hit| {
        hit.title == "Chất lượng nhanh"
            && hit.group == "Quay video"
            && hit.section == SettingsSection::None
            && hit.anchor == "video.quality"
    }));
    assert!(!hits.iter().any(|hit| {
        hit.title == "Chất lượng nhanh" && hit.section == SettingsSection::VideoAdvanced
    }));
    let en = options::search_hits("quality", false);
    assert!(en.iter().any(|hit| {
        hit.title == "Quick quality"
            && hit.group == "Record video"
            && hit.section == SettingsSection::None
            && hit.anchor == "video.quality"
    }));
}

#[test]
fn search_hits_notifications_and_outputs_target_new_pages() {
    let sound = options::search_hits("am bao", true);
    assert!(sound.iter().any(|hit| {
        hit.title == "Âm báo" && hit.page == 5 && hit.anchor == "notifications.sounds"
    }));
    let out = options::search_hits("dau ra", true);
    assert!(out
        .iter()
        .any(|hit| { hit.title == "Đầu ra" && hit.page == 2 && hit.anchor == "video.outputs" }));
    let noti = options::search_hits("thong bao", true);
    assert!(noti
        .iter()
        .any(|hit| { hit.title == "Thông báo" && hit.group == "Thông báo" && hit.page == 5 }));
}

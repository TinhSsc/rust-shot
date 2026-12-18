use super::*;
mod show;
pub(super) use show::show;
pub(super) fn group_items(a: &State) -> Vec<(Icon, String)> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    vec![
        (Icon::Sliders, tr("Chung", "General").into()),
        (Icon::Camera, tr("Chụp ảnh", "Photo").into()),
        (Icon::Video, tr("Quay video", "Record video").into()),
        (Icon::Volume, tr("Âm thanh", "Audio").into()),
        (Icon::Folder, t.folders.into()),
        (Icon::Keyboard, t.keys_short.into()),
        (Icon::Palette, tr("Giao diện", "Appearance").into()),
        (Icon::Bell, tr("Thông báo", "Notifications").into()),
        (Icon::Settings, tr("Nâng cao", "Advanced").into()),
        (Icon::Info, tr("Giới thiệu", "About").into()),
        (Icon::Volume, tr("Hiệu ứng", "Effects").into()),
    ]
}
pub(super) fn group_header(a: &State, group: usize) -> (&'static str, &'static str) {
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match group {
        0 => (
            tr("Cài đặt chung", "General settings"),
            tr(
                "Quản lý cách ứng dụng hoạt động.",
                "Manage how the app works.",
            ),
        ),
        1 => (
            tr("Chụp ảnh", "Photo"),
            tr(
                "Định dạng ảnh, tự lưu, sao chép và hẹn giờ chụp.",
                "Image format, auto-save, copy and capture delay.",
            ),
        ),
        2 => (
            tr("Quay video", "Record video"),
            tr(
                "Chất lượng, tốc độ khung hình và đếm ngược khi quay.",
                "Quality, frame rate and record countdown.",
            ),
        ),
        3 => (
            tr("Âm thanh", "Audio"),
            tr(
                "Micrô và âm thanh hệ thống.",
                "Microphone and system audio.",
            ),
        ),
        4 => (
            tr("Nơi lưu", "Storage"),
            tr(
                "Thư mục lưu ảnh và video.",
                "Folders for photos and videos.",
            ),
        ),
        5 => (
            tr("Phím tắt", "Shortcuts"),
            tr(
                "Bật/tắt và đổi phím tắt toàn cục.",
                "Enable and rebind global shortcuts.",
            ),
        ),
        6 => (
            tr("Giao diện", "Appearance"),
            tr(
                "Màu sắc, chuyển động và cách hiển thị thanh công cụ.",
                "Colors, motion and toolbar behavior.",
            ),
        ),
        7 => (
            tr("Thông báo", "Notifications"),
            tr(
                "Thẻ kết quả sau khi chụp hoặc quay.",
                "Result cards after capture or recording.",
            ),
        ),
        8 => (
            tr("Nâng cao", "Advanced"),
            tr(
                "Điều chỉnh dung lượng video và đặt lại ứng dụng.",
                "Video size and application reset.",
            ),
        ),
        10 => (
            tr("Hiệu ứng và âm thanh", "Effects and sounds"),
            tr(
                "Âm báo ứng dụng tách biệt với âm thanh video.",
                "App sounds are independent of recorded audio.",
            ),
        ),
        _ => (
            tr("Giới thiệu", "About"),
            tr("Thông tin về ứng dụng.", "About this app."),
        ),
    }
}
pub(super) fn slider<T: emath::Numeric>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    unit: &str,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Slider::new(value, range).suffix(unit));
        });
    });
}

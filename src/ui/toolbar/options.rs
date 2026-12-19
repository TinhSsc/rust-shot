const SEARCH_ENTRIES: &[(usize, &str, &str, &str)] = &[
    (
        0,
        "Chung",
        "General",
        "ngôn ngữ khởi động đóng cửa sổ khi mở nhớ vị trí vùng chế độ giao diện chủ đề loại chữ chuyển động thông báo âm báo hiệu ứng",
    ),
    (
        0,
        "Khởi động cùng Windows",
        "Start with Windows",
        "startup khoi dong",
    ),
    (0, "Khi đóng cửa sổ", "When closing", "dong cua so khay an"),
    (
        0,
        "Giao diện",
        "Appearance",
        "giao dien chu de theme loai chu font chuyen dong thong bao am bao",
    ),
    (
        0,
        "Chủ đề",
        "Theme",
        "chu de theme mau sac sang toi dem xanh giay am rung tuong phan cao",
    ),
    (
        0,
        "Loại chữ",
        "Font",
        "loai chu font chu arial tahoma verdana calibri georgia",
    ),
    (
        0,
        "Thông báo",
        "Notifications",
        "thong bao thoi gian hien thi gop thanh thoi gian bao hoan tat",
    ),
    (
        0,
        "Âm báo",
        "Sounds",
        "am bao am luong man trap canh bao loi",
    ),
    (
        0,
        "Chuyển động",
        "Motion",
        "chuyen dong giam chuyen dong theo windows",
    ),
    (
        0,
        "Hiệu ứng và âm báo",
        "Effects and sounds",
        "hieu ung loe sang vien vung quay chi tiet chuyen dong am thanh",
    ),
    (
        1,
        "Chụp ảnh",
        "Photo",
        "dinh dang tu luu sao chep hen gio con tro chup khi tha",
    ),
    (
        1,
        "Chụp khi thả chuột",
        "Capture on release",
        "chup khi tha chuot capture on release",
    ),
    (
        1,
        "Chất lượng ảnh",
        "Image quality",
        "chat luong jpg webp quality",
    ),
    (
        1,
        "Bảo vệ clipboard",
        "Clipboard protection",
        "bao ve clipboard lich su dong bo",
    ),
    (1, "Bắt cạnh cửa sổ", "Snap to windows", "bat canh cua so"),
    (
        2,
        "Quay video",
        "Record video",
        "quay video fps dem nguoc con tro am thanh xuat video",
    ),
    (
        2,
        "Âm thanh",
        "Audio",
        "am thanh mic micro tieng may chua ho tro",
    ),
    (
        2,
        "Cấu hình xuất",
        "Export configuration",
        "xuat video export mp4",
    ),
    (
        2,
        "Giữ nguồn sau khi xuất",
        "Keep source after export",
        "giu nguon sau khi xuat",
    ),
    (
        3,
        "Nơi lưu",
        "Storage",
        "thu muc mau ten tien to hau to thu muc tam",
    ),
    (3, "Mẫu tên", "Name template", "mau ten prefix suffix index"),
    (4, "Phím tắt", "Shortcuts", "phim tat shortcut to hop"),
    (
        5,
        "Giới thiệu",
        "About",
        "gioi thieu phien ban chay ngam thoat ung dung",
    ),
];

use super::*;
mod show;
pub(super) use show::show;
pub const PAGE_COUNT: usize = 6;

pub(super) fn group_items(a: &State) -> Vec<(Icon, String)> {
    let t = a.prefs.lang.text();
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    vec![
        (Icon::Sliders, tr("Chung", "General").into()),
        (Icon::Camera, tr("Chụp ảnh", "Photo").into()),
        (Icon::Video, tr("Quay video", "Record video").into()),
        (Icon::Folder, tr("Nơi lưu", "Storage").into()),
        (Icon::Keyboard, t.keys_short.into()),
        (Icon::Info, tr("Giới thiệu", "About").into()),
    ]
}

pub(super) fn group_header(a: &State, group: usize) -> (&'static str, &'static str) {
    let vi = a.prefs.lang == Language::Vi;
    let tr = |v: &'static str, e: &'static str| if vi { v } else { e };
    match group {
        0 => (
            tr("Cài đặt chung", "General settings"),
            tr(
                "Khởi động, đóng cửa sổ, giao diện và thông báo.",
                "Startup, closing, appearance and notifications.",
            ),
        ),
        1 => (
            tr("Chụp ảnh", "Photo"),
            tr(
                "Định dạng, tự lưu, sao chép và hẹn giờ chụp.",
                "Image format, auto-save, copy and capture delay.",
            ),
        ),
        2 => (
            tr("Quay video", "Record video"),
            tr(
                "Chất lượng, tốc độ khung hình, âm thanh và xuất video.",
                "Quality, frame rate, audio and export.",
            ),
        ),
        3 => (
            tr("Nơi lưu", "Storage"),
            tr(
                "Thư mục, mẫu tên tệp và dữ liệu tạm.",
                "Folders, file name template and temporary data.",
            ),
        ),
        4 => (
            tr("Phím tắt", "Shortcuts"),
            tr(
                "Bật/tắt và đổi phím tắt toàn cục.",
                "Enable and rebind global shortcuts.",
            ),
        ),
        _ => (
            tr("Giới thiệu", "About"),
            tr("Thông tin về ứng dụng.", "About this app."),
        ),
    }
}

pub(crate) fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        out.push(match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            _ => c,
        });
    }
    out
}

pub(crate) fn search_pages(query: &str, vi: bool) -> Vec<(usize, &'static str)> {
    let q = fold(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(usize, &'static str, bool)> = Vec::new();
    for (page, vi_label, en_label, keys) in SEARCH_ENTRIES {
        let name = if vi { vi_label } else { en_label };
        let folded_name = fold(name);
        let folded_keys = fold(keys);
        if folded_name.starts_with(&q) || folded_keys.split_whitespace().any(|w| w.starts_with(&q))
        {
            hits.push((*page, name, true));
        } else if folded_name.contains(&q) || folded_keys.contains(&q) {
            hits.push((*page, name, false));
        }
    }
    hits.sort_by_key(|(page, _, starts)| (!*starts, *page));
    hits.into_iter().map(|(p, name, _)| (p, name)).collect()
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

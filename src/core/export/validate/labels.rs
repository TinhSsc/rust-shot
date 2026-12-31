use super::IssueCode;
use crate::i18n::Language;

pub fn issue_code(code: IssueCode, lang: Language) -> String {
    match (code, lang) {
        (IssueCode::NoOutputs, Language::Vi) => "Cần ít nhất một đầu ra".into(),
        (IssueCode::NoOutputs, Language::En) => "At least one output is required".into(),
        (IssueCode::TooManyOutputs, Language::Vi) => "Tối đa 3 đầu ra".into(),
        (IssueCode::TooManyOutputs, Language::En) => "Three outputs at most".into(),
        (IssueCode::NoEnabled, Language::Vi) => "Bật ít nhất một đầu ra".into(),
        (IssueCode::NoEnabled, Language::En) => "Enable at least one output".into(),
        (IssueCode::DuplicateId, Language::Vi) => "ID đầu ra bị trùng".into(),
        (IssueCode::DuplicateId, Language::En) => "Duplicate output id".into(),
        (IssueCode::DuplicateSuffix, Language::Vi) => "Hậu tố tệp bị trùng".into(),
        (IssueCode::DuplicateSuffix, Language::En) => "Duplicate file suffix".into(),
        (IssueCode::BadName, Language::Vi) => "Tên đầu ra trống".into(),
        (IssueCode::BadName, Language::En) => "Output name is empty".into(),
        (IssueCode::BadSuffix, Language::Vi) => "Hậu tố có ký tự không hợp lệ".into(),
        (IssueCode::BadSuffix, Language::En) => "Suffix has invalid characters".into(),
        (IssueCode::BadPrefix, Language::Vi) => "Tiền tố có ký tự không hợp lệ".into(),
        (IssueCode::BadPrefix, Language::En) => "Prefix has invalid characters".into(),
        (IssueCode::BadTemplateName, Language::Vi) => "Mẫu tên tệp không hợp lệ".into(),
        (IssueCode::BadTemplateName, Language::En) => "File name template is invalid".into(),
        (IssueCode::BadDir, Language::Vi) => "Thư mục không hợp lệ hoặc chứa ..".into(),
        (IssueCode::BadDir, Language::En) => "Folder is invalid or contains ..".into(),
        (IssueCode::CodecContainer, Language::Vi) => "Codec không dùng được với container này".into(),
        (IssueCode::CodecContainer, Language::En) => "Codec does not fit this container".into(),
        (IssueCode::OddSize, Language::Vi) => "Kích thước phải là số chẵn".into(),
        (IssueCode::OddSize, Language::En) => "Size must be even".into(),
        (IssueCode::SizeRange, Language::Vi) => "Kích thước ngoài khoảng 16–7680".into(),
        (IssueCode::SizeRange, Language::En) => "Size outside 16–7680".into(),
        (IssueCode::BadFps, Language::Vi) => "FPS ngoài khoảng 1–240".into(),
        (IssueCode::BadFps, Language::En) => "FPS outside 1–240".into(),
        (IssueCode::FpsAboveSource(at), Language::Vi) => {
            format!("FPS đích cao hơn nguồn ({at} fps)")
        }
        (IssueCode::FpsAboveSource(at), Language::En) => {
            format!("Target FPS is above the source ({at} fps)")
        }
        (IssueCode::PixelFormatUnsupported, Language::Vi) => {
            "Pixel format không hợp với codec/encoder này".into()
        }
        (IssueCode::PixelFormatUnsupported, Language::En) => {
            "Pixel format is not supported by this codec/encoder".into()
        }
        (IssueCode::TuneUnsupported, Language::Vi) => "Tune chỉ dùng cho H.264".into(),
        (IssueCode::TuneUnsupported, Language::En) => "Tune is H.264 only".into(),
        (IssueCode::LosslessNeedsCpu, Language::Vi) => {
            "Lossless dùng CPU tự động; GPU có thể bỏ qua tệp này".into()
        }
        (IssueCode::LosslessNeedsCpu, Language::En) => {
            "Lossless falls back to CPU; GPU may skip this file".into()
        }
        (IssueCode::BadBitrate, Language::Vi) => "Bitrate ngoài khoảng 100–200000 kb/s".into(),
        (IssueCode::BadBitrate, Language::En) => "Bitrate outside 100–200000 kbps".into(),
        (IssueCode::BadCrf(q), Language::Vi) => format!("CRF {q} ngoài khoảng cho phép"),
        (IssueCode::BadCrf(q), Language::En) => format!("CRF {q} is out of range"),
        (IssueCode::BadGop, Language::Vi) => "GOP phải là 0 (tự động) hoặc 1–1200 khung".into(),
        (IssueCode::BadGop, Language::En) => "GOP must be 0 (auto) or 1–1200 frames".into(),
        (IssueCode::AudioRequired, Language::Vi) => {
            "Chưa thu được âm thanh nên không thể bắt buộc có tiếng".into()
        }
        (IssueCode::AudioRequired, Language::En) => {
            "Audio capture is not available, so required audio cannot be guaranteed".into()
        }
        (IssueCode::BadAudioRate, Language::Vi) => "Bitrate âm thanh ngoài khoảng 32–512 kb/s".into(),
        (IssueCode::BadAudioRate, Language::En) => "Audio bitrate outside 32–512 kbps".into(),
        (IssueCode::Upscale, Language::Vi) => "Đầu ra lớn hơn nguồn, hình sẽ được phóng to".into(),
        (IssueCode::Upscale, Language::En) => {
            "Output is larger than the source and will be upscaled".into()
        }
        (IssueCode::AlphaUnsupported, Language::Vi) => {
            "Nền trong suốt cần WebM + VP9 (alpha thật). Hãy chuyển định dạng sang WebM + VP9."
                .into()
        }
        (IssueCode::AlphaUnsupported, Language::En) => {
            "A transparent background needs WebM + VP9 (real alpha). Switch the format to WebM + VP9."
                .into()
        }
        (IssueCode::BadZoom, Language::Vi) => "Zoom ngoài khoảng 5%–500%".into(),
        (IssueCode::BadZoom, Language::En) => "Zoom is outside 5%–500%".into(),
        (IssueCode::MissingBackgroundImage, Language::Vi) => {
            "Không tìm thấy ảnh nền; tạm dùng màu đơn cho tới khi chọn lại.".into()
        }
        (IssueCode::MissingBackgroundImage, Language::En) => {
            "Background image not found; using a solid colour until you pick one.".into()
        }
        (IssueCode::NoSources, Language::Vi) => "Chưa có nguồn nào được chọn để quay".into(),
        (IssueCode::NoSources, Language::En) => "No source is selected for recording".into(),
    }
}

impl IssueCode {
    pub fn text(self, vi: bool) -> String {
        issue_code(self, Language::from_vi(vi))
    }
}

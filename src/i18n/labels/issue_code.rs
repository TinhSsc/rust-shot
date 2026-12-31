use super::Language;

pub fn issue_code(key: &str, arg: &str, lang: Language) -> String {
    match (key, lang) {
        ("NoOutputs", Language::Vi) => "Cần ít nhất một đầu ra".into(),
        ("NoOutputs", Language::En) => "At least one output is required".into(),
        ("TooManyOutputs", Language::Vi) => "Tối đa 3 đầu ra".into(),
        ("TooManyOutputs", Language::En) => "Three outputs at most".into(),
        ("NoEnabled", Language::Vi) => "Bật ít nhất một đầu ra".into(),
        ("NoEnabled", Language::En) => "Enable at least one output".into(),
        ("DuplicateId", Language::Vi) => "ID đầu ra bị trùng".into(),
        ("DuplicateId", Language::En) => "Duplicate output id".into(),
        ("DuplicateSuffix", Language::Vi) => "Hậu tố tệp bị trùng".into(),
        ("DuplicateSuffix", Language::En) => "Duplicate file suffix".into(),
        ("BadName", Language::Vi) => "Tên đầu ra trống".into(),
        ("BadName", Language::En) => "Output name is empty".into(),
        ("BadSuffix", Language::Vi) => "Hậu tố có ký tự không hợp lệ".into(),
        ("BadSuffix", Language::En) => "Suffix has invalid characters".into(),
        ("BadPrefix", Language::Vi) => "Tiền tố có ký tự không hợp lệ".into(),
        ("BadPrefix", Language::En) => "Prefix has invalid characters".into(),
        ("BadTemplateName", Language::Vi) => "Mẫu tên tệp không hợp lệ".into(),
        ("BadTemplateName", Language::En) => "File name template is invalid".into(),
        ("BadDir", Language::Vi) => "Thư mục không hợp lệ hoặc chứa ..".into(),
        ("BadDir", Language::En) => "Folder is invalid or contains ..".into(),
        ("CodecContainer", Language::Vi) => "Codec không dùng được với container này".into(),
        ("CodecContainer", Language::En) => "Codec does not fit this container".into(),
        ("OddSize", Language::Vi) => "Kích thước phải là số chẵn".into(),
        ("OddSize", Language::En) => "Size must be even".into(),
        ("SizeRange", Language::Vi) => "Kích thước ngoài khoảng 16–7680".into(),
        ("SizeRange", Language::En) => "Size outside 16–7680".into(),
        ("BadFps", Language::Vi) => "FPS ngoài khoảng 1–240".into(),
        ("BadFps", Language::En) => "FPS outside 1–240".into(),
        ("FpsAboveSource", Language::Vi) => {
            format!("FPS đích cao hơn nguồn ({arg} fps)")
        }
        ("FpsAboveSource", Language::En) => {
            format!("Target FPS is above the source ({arg} fps)")
        }
        ("PixelFormatUnsupported", Language::Vi) => {
            "Pixel format không hợp với codec/encoder này".into()
        }
        ("PixelFormatUnsupported", Language::En) => {
            "Pixel format is not supported by this codec/encoder".into()
        }
        ("TuneUnsupported", Language::Vi) => "Tune chỉ dùng cho H.264".into(),
        ("TuneUnsupported", Language::En) => "Tune is H.264 only".into(),
        ("LosslessNeedsCpu", Language::Vi) => {
            "Lossless dùng CPU tự động; GPU có thể bỏ qua tệp này".into()
        }
        ("LosslessNeedsCpu", Language::En) => {
            "Lossless falls back to CPU; GPU may skip this file".into()
        }
        ("BadBitrate", Language::Vi) => "Bitrate ngoài khoảng 100–200000 kb/s".into(),
        ("BadBitrate", Language::En) => "Bitrate outside 100–200000 kbps".into(),
        ("BadCrf", Language::Vi) => format!("CRF {arg} ngoài khoảng cho phép"),
        ("BadCrf", Language::En) => format!("CRF {arg} is out of range"),
        ("BadGop", Language::Vi) => "GOP phải là 0 (tự động) hoặc 1–1200 khung".into(),
        ("BadGop", Language::En) => "GOP must be 0 (auto) or 1–1200 frames".into(),
        ("AudioRequired", Language::Vi) => {
            "Chưa thu được âm thanh nên không thể bắt buộc có tiếng".into()
        }
        ("AudioRequired", Language::En) => {
            "Audio capture is not available, so required audio cannot be guaranteed".into()
        }
        ("BadAudioRate", Language::Vi) => "Bitrate âm thanh ngoài khoảng 32–512 kb/s".into(),
        ("BadAudioRate", Language::En) => "Audio bitrate outside 32–512 kbps".into(),
        ("Upscale", Language::Vi) => "Đầu ra lớn hơn nguồn, hình sẽ được phóng to".into(),
        ("Upscale", Language::En) => {
            "Output is larger than the source and will be upscaled".into()
        }
        ("AlphaUnsupported", Language::Vi) => {
            "Nền trong suốt cần WebM + VP9 (alpha thật). Hãy chuyển định dạng sang WebM + VP9."
                .into()
        }
        ("AlphaUnsupported", Language::En) => {
            "A transparent background needs WebM + VP9 (real alpha). Switch the format to WebM + VP9."
                .into()
        }
        ("BadZoom", Language::Vi) => "Zoom ngoài khoảng 5%–500%".into(),
        ("BadZoom", Language::En) => "Zoom is outside 5%–500%".into(),
        ("MissingBackgroundImage", Language::Vi) => {
            "Không tìm thấy ảnh nền; tạm dùng màu đơn cho tới khi chọn lại.".into()
        }
        ("MissingBackgroundImage", Language::En) => {
            "Background image not found; using a solid colour until you pick one.".into()
        }
        ("NoSources", Language::Vi) => "Chưa có nguồn nào được chọn để quay".into(),
        ("NoSources", Language::En) => "No source is selected for recording".into(),
        (_, _) => String::new(),
    }
}

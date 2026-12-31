mod en;
pub mod labels;
pub mod messages;
pub mod search_keys;
mod vi;

include!(concat!(env!("OUT_DIR"), "/i18n_text.rs"));

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub enum Language {
    Vi,
    #[default]
    En,
}
pub const SEARCH_KEYS_GENERAL: &str = "ngôn ngữ khởi động đóng cửa sổ biểu tượng taskbar khay khi mở nhớ vị trí vùng chế độ giao diện chủ đề loại chữ chuyển động thông báo âm báo hiệu ứng";
pub fn text(vi: bool) -> &'static Text {
    Language::from_vi(vi).text()
}
impl Language {
    pub fn text(self) -> &'static Text {
        match self {
            Self::Vi => &vi::TEXT,
            Self::En => &en::TEXT,
        }
    }
    pub fn from_vi(vi: bool) -> Self {
        if vi {
            Self::Vi
        } else {
            Self::En
        }
    }
}

/// Lowercase and strip Vietnamese diacritics for accent-insensitive search.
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
            other => other,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_are_complete() {
        for t in [Language::En.text(), Language::Vi.text()] {
            for s in t.all() {
                assert!(!s.trim().is_empty());
            }
        }
    }

    #[test]
    fn translations_have_no_emoji_or_control_glyphs() {
        let prose = "·…—–«»×≈≥•←→↑↓";
        for t in [Language::En.text(), Language::Vi.text()] {
            for s in t.all() {
                for ch in s.chars() {
                    assert!(
                        ch.is_ascii() || ch.is_alphabetic() || prose.contains(ch),
                        "non-text glyph {ch:?} (U+{:04X}) in {s:?}",
                        ch as u32
                    );
                }
            }
        }
    }
}

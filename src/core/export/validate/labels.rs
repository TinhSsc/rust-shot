use super::IssueCode;
use crate::i18n::Language;

impl IssueCode {
    pub fn text(self, vi: bool) -> String {
        let (key, arg) = match self {
            Self::FpsAboveSource(v) => ("FpsAboveSource", v.to_string()),
            Self::BadCrf(q) => ("BadCrf", q.to_string()),
            other => (
                match other {
                    Self::NoOutputs => "NoOutputs",
                    _ => "",
                },
                String::new(),
            ),
        };
        let key = if key.is_empty() {
            format!("{self:?}")
        } else {
            key.into()
        };
        crate::i18n::labels::issue_code::issue_code(&key, &arg, Language::from_vi(vi))
    }
}

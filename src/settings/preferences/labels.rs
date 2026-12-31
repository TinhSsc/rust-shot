use crate::i18n::Language;

pub fn motion_level(m: super::MotionLevel, lang: Language) -> &'static str {
    crate::i18n::labels::preferences::motion_level(&format!("{m:?}"), lang)
}

pub fn load_issue(issue: &super::LoadIssue, lang: Language) -> String {
    let (key, arg) = match issue {
        super::LoadIssue::NewerVersion(v) => ("NewerVersion", v.to_string()),
        other => (
            match other {
                super::LoadIssue::CorruptRecovered => "CorruptRecovered",
                _ => "",
            },
            String::new(),
        ),
    };
    let key = if key.is_empty() {
        format!("{issue:?}")
    } else {
        key.into()
    };
    crate::i18n::labels::preferences::load_issue(&key, &arg, lang)
}

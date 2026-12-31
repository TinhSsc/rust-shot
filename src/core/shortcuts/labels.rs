use super::Id;
use crate::i18n::Language;

pub fn action_name(id: Id, lang: Language) -> &'static str {
    crate::i18n::labels::shortcuts::action_name(&format!("{id:?}"), lang)
}

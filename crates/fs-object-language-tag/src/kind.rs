//! `LanguageTag`: the kind of object "language tag".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_object::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Language, LanguageProblem};

/// The kind of object "language tag". Make one with `Object::<LanguageTag>::make(id, "pt-BR")`.
#[derive(Clone, Copy, Debug)]
pub struct LanguageTag;

impl Declared for LanguageTag {
    const NAME: &'static str = "language-tag";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Everyone;
    const AI_CEILING: AiCeiling = AiCeiling::ReadWrite;
}

impl Kind for LanguageTag {
    type Value = Language;
    type Problem = LanguageProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Language, LanguageProblem> {
        Language::parse(raw)
    }

    fn text(value: &Language) -> String {
        value.as_str().to_owned()
    }
}

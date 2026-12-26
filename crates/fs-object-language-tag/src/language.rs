//! `Language`: a BCP 47 language tag (RFC 5646).
//!
//! Pattern: Adapter over the free crate `oxilangtag` (well-formedness and case normalisation per RFC 5646); the value object around it is
//! ours. Well-formed only: whether the subtags are registered at IANA is not checked. The checker is a copy of the one in
//! `fs-kernel-types` and is held byte-equal with it by the shared cases (the kernel removes its own at count 0).

use oxilangtag::LanguageTag;

use crate::LanguageProblem;

/// The longest raw text (before trimming) that is looked at: no language tag is near this long.
const RAW_LIMIT: usize = 1024;

/// A well-formed language tag in the case RFC 5646 recommends (`de`, `pt-BR`, `zh-Hant-TW`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Language(String);

impl Language {
    /// From what was typed (spaces around it do not matter): the ONE pure BCP 47 parse; the check of the kind calls it. It makes a
    /// VALUE for those who only need the tag (a language chain); an OBJECT still comes only through the contract
    /// (`Object::<LanguageTag>::make`).
    ///
    /// # Errors
    /// The first rule the text breaks.
    pub fn parse(typed: &str) -> Result<Self, LanguageProblem> {
        // bound the work first: no language tag is longer than this, and nothing may trim or parse a megabyte
        if typed.len() > RAW_LIMIT {
            return Err(LanguageProblem::BadLanguage);
        }
        let t = typed.trim();
        if t.is_empty() {
            return Err(LanguageProblem::Empty);
        }
        LanguageTag::parse_and_normalize(t)
            .map(|tag| Self(tag.into_inner()))
            .map_err(|_| LanguageProblem::BadLanguage)
    }

    /// The tag in the case RFC 5646 recommends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The primary language subtag (`de` of `de-CH`, `zh` of `zh-Hant-TW`). A `Language` is valid by construction (only `parse` makes
    /// one and it refuses what is not BCP 47), so the parse here cannot fail and the empty fallback is never reached; it is no
    /// `Option` for that reason (unlike the script and the region, which a tag may lack).
    #[must_use]
    pub fn primary_language(&self) -> String {
        LanguageTag::parse(self.0.as_str())
            .map(|tag| tag.primary_language().to_owned())
            .unwrap_or_default()
    }

    /// The script subtag (`Hant` of `zh-Hant-TW`), if the tag names one.
    #[must_use]
    pub fn script(&self) -> Option<String> {
        let tag = LanguageTag::parse(self.0.as_str()).ok()?;
        tag.script().map(str::to_owned)
    }

    /// The region subtag (`CH` of `de-CH`), if the tag names one.
    #[must_use]
    pub fn region(&self) -> Option<String> {
        let tag = LanguageTag::parse(self.0.as_str()).ok()?;
        tag.region().map(str::to_owned)
    }
}

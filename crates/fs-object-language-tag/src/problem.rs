//! `LanguageProblem`: why typed text is not a language tag.
//!
//! Pattern: Value object – a plain code. The code words are the SAME as those of the kernel's `TypeProblem` (the shared cases compare them);
//! No `Deserialize`: it is not a stored form.

/// Why typed text is not a language tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LanguageProblem {
    /// Nothing typed.
    Empty,
    /// Not a well-formed BCP 47 tag.
    BadLanguage,
}

impl LanguageProblem {
    /// The code word (the name of the variant, as the kernel writes it).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::BadLanguage => "BadLanguage",
        }
    }
}

impl std::fmt::Display for LanguageProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for LanguageProblem {}

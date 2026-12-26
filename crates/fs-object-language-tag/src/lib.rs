//! Pattern: Value kind of the object contract – the language tag as a kind of object (`LanguageTag`), with its value type
//! [`Language`] and its refusal [`LanguageProblem`].
//!
//! The kind declares what the contract enforces. A language tag is plain public vocabulary, so it takes the weakest honest values of
//! the contract: marking `Open` (no mask, `Debug` shows the value), sight owner only (the default; a wider sight is the person's choice
//! per field in a composite, never a const here) and an AI ceiling of read and write. A change of any of the three is a change of the
//! kind: the golden row in `tests/declaration.rs` turns red and forces the `VERSION` step in the same head.
//!
//! The crate depends on `fs-object` only: no other kernel crate.

mod kind;
mod language;
mod problem;

#[cfg(test)]
mod oracle_tests;
#[cfg(test)]
mod subtag_tests;

pub use kind::LanguageTag;
pub use language::Language;
pub use problem::LanguageProblem;

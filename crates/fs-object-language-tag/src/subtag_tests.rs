//! Unit rows of the subtag accessors (the constructor is crate-private).
//!
//! Pattern: Example test (subtags of well-formed tags).
//! Written with AI help (Claude Sonnet 5.5).

use crate::Language;

fn tag(text: &str) -> Language {
    Language::parse(text).unwrap()
}

#[test]
fn a_plain_language_has_no_script_and_no_region() {
    let de = tag("de");
    assert_eq!(de.primary_language(), "de");
    assert_eq!(de.script(), None);
    assert_eq!(de.region(), None);
}

#[test]
fn a_region_is_told_in_the_case_of_the_recommendation() {
    let swiss = tag("DE-ch");
    assert_eq!(swiss.as_str(), "de-CH");
    assert_eq!(swiss.primary_language(), "de");
    assert_eq!(swiss.region().as_deref(), Some("CH"));
}

#[test]
fn script_and_region_are_both_told() {
    let t = tag("zh-hant-tw");
    assert_eq!(t.as_str(), "zh-Hant-TW");
    assert_eq!(t.primary_language(), "zh");
    assert_eq!(t.script().as_deref(), Some("Hant"));
    assert_eq!(t.region().as_deref(), Some("TW"));
}

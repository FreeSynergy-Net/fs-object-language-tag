//! The public pure parse and the check of the kind are ONE parser: for every shared case (`tests/data/cases.toml`) `Language::parse`
//! and `Object::<LanguageTag>::make` agree on good and bad tags, and on the canonical text of the good ones.
//!
//! Pattern: Agreement test (two public ways in, one answer).
//! Written with AI help (Claude Sonnet 5.5).

use fs_object::Object;
use fs_object_language_tag::{Language, LanguageTag};

/// A fixed id (version 7): the contract takes the id from the caller.
fn id() -> fs_object::ObjectId {
    fs_object::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn inputs() -> Vec<String> {
    let text = include_str!("data/cases.toml");
    let table: toml::Table = text.parse().unwrap();
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_table().unwrap()["input"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn parse_and_the_kind_check_agree_on_every_shared_case() {
    let cases = inputs();
    assert_ne!(cases.len(), 0, "the shared cases are read");
    for input in cases {
        let value = Language::parse(&input);
        let object = Object::<LanguageTag>::make(id(), &input);
        assert_eq!(value.is_ok(), object.is_ok(), "{input:?}");
        if let (Ok(value), Ok(planned)) = (value, object) {
            assert_eq!(value.as_str(), planned.object.text().as_str(), "{input:?}");
        }
    }
}

#[test]
fn a_tag_of_spaces_or_over_the_bound_is_no_language() {
    assert!(Language::parse("   ").is_err());
    assert!(Language::parse(&"a".repeat(2000)).is_err());
}

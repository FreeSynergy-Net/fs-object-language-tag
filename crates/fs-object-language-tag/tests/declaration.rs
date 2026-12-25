//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the open `Debug` the contract promises for an open kind.

use fs_object::{AiCeiling, Declaration, Kind, Marking, Object, Sight, declaration_of};
use fs_object_language_tag::LanguageTag;

#[test]
fn the_golden_declaration_row_of_the_language_kind() {
    assert_eq!(
        declaration_of::<LanguageTag>(),
        Declaration {
            marking: Marking::Open,
            sight: Sight::Owner,
            ai_ceiling: AiCeiling::ReadWrite,
        }
    );
    assert_eq!(LanguageTag::VERSION, 1);
    assert_eq!(LanguageTag::NAME, "language-tag");
}

/// An open kind is public vocabulary: the bare value type shows its value in `Debug` (no mask).
#[test]
fn the_value_type_shows_its_value_in_debug() {
    let planned = Object::<LanguageTag>::make("pt-BR").expect("a value");
    let value = planned.object.value();
    assert!(format!("{value:?}").contains("pt-BR"));
}

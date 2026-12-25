# fs-object-language-tag

The language tag (the BCP 47 language tag (RFC 5646, well-formed, case normalised)) as a value kind of the object contract (`fs-object`). The crate brings the kind `LanguageTag`, its value type `Language` and its refusal `LanguageProblem`. An object is made only through the contract: `Object::<LanguageTag>::make("pt-BR")`.

The kind declares: marking `Open` (plain public vocabulary, `Debug` shows the value), sight owner only, AI ceiling read and write. A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`).

The crate depends on `fs-object` only. It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.

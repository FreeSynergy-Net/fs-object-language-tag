# Changelog

Version = tag.

## Unreleased

- Added (AI-written, Claude Sonnet 5.5): the value kind `LanguageTag` of the object contract (`fs-object` 0.7.1): the check of the language tag (BCP 47 (RFC 5646)), the value type `Language` and the refusal `LanguageProblem`. Declared: marking `Open`, sight owner only, AI ceiling read and write; the golden declaration row pins it.
- The shared accept and refuse cases are kept as data (`tests/data/cases.toml`, a byte copy of the file `language` of the kernel's `check-cases`), so the crate has no kernel dependency. The checker and the refusal words are the earlier format child's, byte-equal.
- The checker (`parse`) is crate-private, so the only public way in is the contract (`Object::<LanguageTag>::make`); a text over 1024 bytes is refused before any work.

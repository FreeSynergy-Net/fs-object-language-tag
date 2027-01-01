# Changelog

Version = tag.

## 0.1.0

- The release caller pins the accepted signer commit of the library callers (fs-tool-release f40a552b), so the attestation of the release is accepted by the index.
- Working version, only lightly tested, may change (written with AI help, Claude Sonnet 5.5). The crate requires `fs-object` 0.10.0 (the kind contract) and ships as its own crate from the sparse Repository index.

- Changed (AI-written, Claude Sonnet 5.5): kernel contract 0.8.0: `Declared` split (the kind declares name, version, marking, sight and AI ceiling in `impl Declared`, check and text stay in `impl Kind`); sight `Everyone` (was `Owner`). `Declared::VERSION` stays 1 (untagged). The golden declaration row follows.
- Added (AI-written, Claude Sonnet 5.5): the value kind `LanguageTag` of the object contract (`fs-object` 0.8.0): the check of the language tag (BCP 47 (RFC 5646)), the value type `Language` and the refusal `LanguageProblem`. Declared: marking `Open`, sight everyone, AI ceiling read and write; the golden declaration row pins it.
- The shared accept and refuse cases are kept as data (`tests/data/cases.toml`, a byte copy of the file `language` of the kernel's `check-cases`), so the crate has no kernel dependency. The checker and the refusal words are the earlier format child's, byte-equal.
- The checker (`parse`) is crate-private, so the only public way in is the contract (`Object::<LanguageTag>::make`); a text over 1024 bytes is refused before any work.

# Open work – fs-object-language-tag

- [ ] 25.12. The wasm32 check; the line for this crate in the wasm crate list of the release tool; the per-crate CI run at the land head (the `Cargo.lock` is made against the index and tracked, no patch).
- [ ] 25.12. Doors row: a kind crate depends only on `fs-object`, never on another kernel crate, also not as a dev-dependency.
- [ ] 25.12. ONE SOURCE OF TRUTH: the checker exists twice for now, in `fs-kernel-types` and in this crate (the cases in `tests/data/cases.toml` equal the kernel's `check-cases` file `language`). The kernel copy is deleted in the ONE types wave; its consumers import `fs_object_language_tag::LanguageTag`. The earlier format child `fs-format-language-tag` (the same checker behind the kernel trait) is replaced by this crate in the same wave.
- [ ] 25.12. Card for the advisor: the declaration is the weakest honest one of the contract for plain public vocabulary: marking `Open`, sight `Owner` (the only sight without role names), AI ceiling `ReadWrite`. Confirm or tighten (for example ceiling `Read`) before the first release; a change is a `VERSION` step.
- [ ] 25.12. The land row compares `tests/data/cases.toml` with the kernel's `check-cases` file on the MAIN of fs-kernel-types at that time.
- [ ] 25.12. Release 0.1.0 after the rows; the repo name is new (`fs-object-language-tag`): the org repo and the allowed-sources line are made by their owners.
- [ ] 25.12. Card for the owner of `fs-object`: `Object::make` applies no size bound before `Kind::check`; one contract-wide bound would cover every kind (this kind bounds its own input first).
- [ ] 25.12. Lock against the index after fs-object 0.8.0 is indexed (the `Cargo.lock` is not changed in the 0.8.0 move).
- [ ] 26.12. Move onto the `fs-object` 0.9.0 model (no chrono, no uuid, no id, no clock in the model) in ONE wave of all kind crates right after 0.9.0 is released and indexed; the recipe is proven first by `fs-object-media-type` (branch `c15/model-090`). Not before: the model shape may still change (kind data cards of the object store), and a crate must not move twice. No committed `[patch]`; the lock comes from the registry.
- [x] 26.12. Subtag accessors for the language chain of the text kind: `Language::primary_language()` and `Language::script()` next to `region()` (rows in `subtag_tests.rs`); the tag text is `as_str()`.

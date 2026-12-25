# Open work – fs-object-language-tag

- [ ] 25.12. The land head needs the indexed `fs-object` 0.7.1 (now only a local patch), the registry lock (`Cargo.lock` is made against the index once 0.7.1 is indexed) and no patch; the fresh-clone `gates.sh --like-ci` proof; the wasm32 check; the line for this crate in the wasm crate list of the release tool; the per-crate CI.
- [ ] 25.12. Doors row: a kind crate depends only on `fs-object`, never on another kernel crate, also not as a dev-dependency.
- [ ] 25.12. The four CI callers (check, release, semver, windows) are copied from the pilot and are pinned at older rounds: all of them move to ONE current tool sha in the pin round BEFORE the first push.
- [ ] 25.12. ONE SOURCE OF TRUTH: the checker exists twice for now, in `fs-kernel-types` and in this crate (the cases in `tests/data/cases.toml` equal the kernel's `check-cases` file `language`). The kernel copy is deleted in the ONE types wave; its consumers import `fs_object_language_tag::LanguageTag`. The earlier format child `fs-format-language-tag` (the same checker behind the kernel trait) is replaced by this crate in the same wave.
- [ ] 25.12. Card for the advisor: the declaration is the weakest honest one of the contract for plain public vocabulary: marking `Open`, sight `Owner` (the only sight without role names), AI ceiling `ReadWrite`. Confirm or tighten (for example ceiling `Read`) before the first release; a change is a `VERSION` step.
- [ ] 25.12. The land row compares `tests/data/cases.toml` with the kernel's `check-cases` file on the MAIN of fs-kernel-types at that time.
- [ ] 25.12. Release 0.1.0 after the rows; the repo name is new (`fs-object-language-tag`): the org repo and the allowed-sources line are made by their owners.
- [ ] 25.12. Card for the owner of `fs-object`: `Object::make` applies no size bound before `Kind::check`; one contract-wide bound would cover every kind (this kind bounds its own input first).

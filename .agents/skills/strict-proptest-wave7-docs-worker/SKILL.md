---
name: strict-proptest-wave7-docs-worker
description: Update the four `CHANGELOG.md` files, the `book/src` guide, the `proptest` README source fragments, and the example trees to document the strict API (`proptest::strict::ensure_property`, `strict_test_support::ensure*`, `Strategy::prop_filter`) and the breaking macro/state-machine behavior. Launched by the `strict-proptest-wave7` orchestrator as a Phase-1 worker (concurrent with the lints worker); not a direct entry point.
---

# Wave 7 Docs Worker

## Objective

Document the strict API and record the strict migration's user-observable changes across the changelogs, the book, the README sources, and the examples — editing README *sources*, never the generated README.

## Documentation contract

Produce exactly this documentation; it is reproduced here so the slice is self-contained.

- Changelogs. Each of the four `CHANGELOG.md` files gains a `## Unreleased` section using the standard subsection order — Breaking Changes, Deprecations, Bug Fixes, New Additions, Nightly-only Breakage, Other Notes — with each change filed under the crate that owns it: the new strict runner API (`proptest::strict`), the breaking `#[property_test]` macro/codegen behavior, the state-machine result behavior, and any removed arbitrary impls.
- Strict surface. The `book/src` guide and the examples show `proptest::strict::ensure_property`, `strict_test_support::ensure*`, and `Strategy::prop_filter`.
- README is generated. `proptest/README.md` is produced by `proptest/gen-readme.sh` from `book/src/*.md` plus `proptest/readme-prologue.md`/`readme-antelogue.md`. Edit those sources and regenerate; never hand-edit `proptest/README.md`.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Preserve `no_std` and `alloc` behavior by gating strict test APIs in `proptest`; do not require changes in `strict-test-support-rs`.
- Keep public legacy macros available during this initiative unless the current wave explicitly changes a generated strict path. Internal migrated tests should stop using `proptest!`, `prop_assert*`, and `prop_assume!` except for explicit legacy-surface tests.
- Use real behavior tests with positive and negative polarity. Do not add tests that exist only to improve coverage numbers.
- Run `cargo +nightly fmt --all` when implementation edits are made. Do not substitute check-only formatting.

## Worker Rules

- Do not commit, amend, reset, rebase, stash, stage, or run `git add`.
- Do not revert another worker's edits. If a touched file already changed, read it and adapt.
- Stay inside the owned write scope. If the correct fix requires files outside the owned scope, stop and report the exact additional files and reason.
- Keep final output short and structured with: `Status`, `Files changed`, `Behavior`, `Tests run`, `Open issues`, and `Stop condition hit`.

## Owned Write Scope

- `proptest/CHANGELOG.md`
- `proptest-macro/CHANGELOG.md`
- `proptest-derive/CHANGELOG.md`
- `proptest-state-machine/CHANGELOG.md`
- `book/src`
- `proptest/readme-prologue.md`
- `proptest/readme-antelogue.md`
- `proptest/examples`
- `proptest-state-machine/examples`

## Required Work

- Add a `## Unreleased` section to each of the four `CHANGELOG.md` files in the standard subsection order, filing the strict runner API, the breaking macro/codegen behavior, the state-machine result behavior, and removed arbitrary impls under the crate that owns each.
- Document `proptest::strict::ensure_property`, `strict_test_support::ensure*`, and `Strategy::prop_filter` in `book/src`, and reflect the breaking `#[property_test]` and state-machine result behavior there.
- Refresh `proptest/examples` and `proptest-state-machine/examples` to the strict result vocabulary, keeping them buildable.
- Edit `proptest/readme-prologue.md`/`readme-antelogue.md` and `book/src`, then regenerate `proptest/README.md` with `proptest/gen-readme.sh`; never hand-edit the generated README.

## Verification

- Regenerate the README from sources: `proptest/gen-readme.sh` (never hand-edit `proptest/README.md`).
- Doc/example builds from the final matrix, where practical: `cargo test -p proptest` and `cargo test -p proptest-state-machine` (these compile the examples and run the doctests).

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if satisfying the assignment would require editing `strict-test-support-rs` or removing its wrapper/facade.
- Stop if preserving `no_std` would require changing `strict-test-support-rs`.
- Stop if a public API break is required outside the active wave contract.

## Final Handoff Format

```text
Status: completed | blocked
Files changed:
- path
Behavior:
- implemented behavior or analysis result
Tests run:
- command: outcome
Open issues:
- issue or none
Stop condition hit: yes | no
```

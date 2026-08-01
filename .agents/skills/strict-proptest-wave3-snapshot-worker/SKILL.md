---
name: strict-proptest-wave3-snapshot-worker
description: Regenerate the `proptest-macro` codegen snapshots and fixture sources in `proptest-macro/src/property_test/codegen/{snapshots,test_data}` and `.../tests/` to match the new strict generated output. Launched by the `strict-proptest-wave3` orchestrator as a Phase-2 worker (after the codegen worker lands the new output); not a direct entry point.
---

# Wave 3 Snapshot Worker

## Objective

Regenerate the `proptest-macro` snapshots and codegen fixtures so they capture the strict generated output — wrappers that return `proptest::strict::TestResult` and call `proptest::strict::ensure_property` — and turn the suite green.

## Expected snapshot output

The regenerated snapshots must reflect the codegen worker's output, reproduced here so the slice is self-contained:

- The generated test returns `#proptest_path::strict::TestResult` and calls `#proptest_path::strict::ensure_property(&strategy, "<context>", |params| { <body> })` — no manual `TestRunner` and no panic-on-`TestError`.
- A custom `proptest_path = ...` resolves the strict module through that path (`#proptest_path::strict::...`); the default path is `::proptest`.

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

- `proptest-macro/src/property_test/codegen/snapshots`
- `proptest-macro/src/property_test/codegen/test_data`
- `proptest-macro/src/property_test/tests/snapshots`
- `proptest-macro/src/property_test/tests/snapshot_tests.rs`

## Coordination

You run in Phase 2, after the codegen worker lands the new generated output — snapshots only make sense once that output is final, so do not start until it is in place. If `cargo test -p proptest-macro` does not yet show the strict codegen, stop and report that you are running out of order. You run concurrently with the integration worker on disjoint files (it owns `proptest/tests/`).

## Required Work

- Regenerate the `insta` snapshots so they show the strict wrapper: `proptest::strict::TestResult` return type, the `ensure_property` call, and custom `proptest_path` resolution.
- Update fixture source files under `test_data` only where the new generated output requires it; keep them as clean, idiomatic Rust inputs, and move parser-edge syntax to quoted input or parser/token/IR tests instead of preserving it as fixture source.
- Review and accept the regenerated snapshots (e.g. `cargo insta review`) so the changes are intentional, then confirm the suite is green.
- Treat snapshot changes as behavior evidence, not formatting churn — every diff must trace to the strict codegen.

## Verification

- `cargo test -p proptest-macro`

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

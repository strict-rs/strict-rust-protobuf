---
name: strict-proptest-wave3-validation-worker
description: Enforce strict `#[property_test]` return validation — reject `()` property bodies and invalid `proptest_path` at compile time — in `proptest-macro/src/property_test/validate.rs`/`utils.rs` with compile-fail fixtures under `proptest/tests/fail`. Launched by the `strict-proptest-wave3` orchestrator as a Phase-1 worker (concurrent with the codegen worker on disjoint files); not a direct entry point.
---

# Wave 3 Validation Worker

## Objective

Make `#[property_test]` reject non-strict inputs at compile time — a `()` property body and an invalid `proptest_path` — with stable, fixture-checkable error messages.

## Compile-rejection contract

Enforce exactly these rejections. They are reproduced here so the slice is self-contained; do not depend on any external plan document.

- A `()` (unit) property body is a compile error whose message explains that strict property tests must return `Result<(), TestFailure>` / `proptest::strict::TestResult`, not `()`.
- An invalid `proptest_path = ...` option is a compile error.

A valid strict body resolves to `proptest::strict::TestResult` (= `Result<(), TestFailure>`), so the diagnostic should steer the author toward that return type.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Treat compile-fail behavior as test-harness behavior, not a source-hygiene exemption. A checked-in failing Rust fixture is acceptable here only for the actual `rustc`/proc-macro diagnostic boundary; parser, normalization, and expansion intent belongs in internal tests, quoted macro input, snapshots, or generated temporary-crate diagnostics.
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

- `proptest-macro/src/property_test/validate.rs`
- `proptest-macro/src/property_test/utils.rs`
- `proptest/tests/fail`

## Coordination

You run concurrently with the codegen worker on disjoint files (it owns `codegen/` and `options.rs`). Your validation logic and its compile-fail fixtures are independent of the codegen worker's generated output, so neither slice blocks the other; the orchestrator integrates and runs the gate after both Phase-1 workers finish.

## Required Work

- Reject a `()` property body with a compile error that points the author at `Result<(), TestFailure>` / `proptest::strict::TestResult`.
- Reject an invalid `proptest_path` option with a compile error.
- Add narrow compile-fail fixtures under `proptest/tests/fail` for the `()` body and the invalid `proptest_path`, each with a `.stderr` expectation, because those cases assert compiler-rendered proc-macro diagnostics.
- Keep each failing fixture's incidental Rust source idiomatic and single-purpose; do not use the fixture as a home for unusual syntax that is merely input to the parser or derive pipeline.
- Keep the emitted error messages stable enough that the `.stderr` fixtures do not churn on unrelated edits.

## Verification

- `cargo test -p proptest --test attr_macro --features attr-macro`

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

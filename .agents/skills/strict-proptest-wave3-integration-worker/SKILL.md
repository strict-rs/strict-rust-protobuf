---
name: strict-proptest-wave3-integration-worker
description: Add `#[property_test]` compile-pass coverage for the strict runner — custom strategy, default `Arbitrary`, explicit config, result-returning bodies, custom `proptest_path` — in `proptest/tests/attr_macro.rs` and `proptest/tests/pass`. Launched by the `strict-proptest-wave3` orchestrator as a Phase-2 worker (after the codegen worker lands the new output); not a direct entry point.
---

# Wave 3 Integration Worker

## Objective

Prove `#[property_test]` pass cases compile and run under the strict runner: migrate the existing fixtures to result-returning bodies and add coverage for custom strategies, default `Arbitrary`, explicit config, and a custom `proptest_path`.

## Pass-coverage contract

A valid strict `#[property_test]` body resolves to `proptest::strict::TestResult` (= `Result<(), TestFailure>`) — e.g. it ends in `Ok(())` or returns an `ensure*` result. A `()` body no longer compiles after this wave, so the runtime regression test and every `tests/pass` fixture must return a strict result. This is reproduced here so the slice is self-contained; do not depend on any external plan document. Pass coverage spans: a custom `#[strategy = ...]`, a default `Arbitrary`-derived argument, an explicit `config = ...`, and a custom `proptest_path = ...`.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Treat `tests/pass` fixtures as normal checked-in Rust source, not as arbitrary input data. Keep them idiomatic and lint-clean; parser-edge or expansion-only intent belongs in quoted macro input, parser/token/IR tests, or targeted snapshots.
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

- `proptest/tests/attr_macro.rs`
- `proptest/tests/pass`

## Coordination

You run in Phase 2, after the codegen worker lands the new generated output — your fixtures exercise that output, so do not start until it is in place. If the strict codegen is not yet present, stop and report that you are running out of order. You run concurrently with the snapshot worker on disjoint files (it owns the `proptest-macro` snapshots and fixtures).

## Required Work

- Migrate the runtime `attr_macro.rs` regression test and the existing `tests/pass` fixtures to result-returning bodies (`proptest::strict::TestResult`, e.g. ending in `Ok(())`), since `()` bodies no longer compile.
- Add `tests/pass` fixtures covering a custom `#[strategy = ...]`, a default `Arbitrary`-derived argument, an explicit `config = ...`, and a custom `proptest_path = ...`.
- Keep pass fixtures focused on valid strict macro behavior; do not smuggle unusual Rust syntax into broad integration fixtures when a narrower parser or snapshot test can express the intent.
- Confirm the runtime test's generated runner propagates `TestFailure` rather than panicking on runner failure.
- Do not convert tests to compatibility paths that hide strict failures.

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

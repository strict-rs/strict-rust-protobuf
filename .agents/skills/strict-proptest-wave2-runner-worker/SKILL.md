---
name: strict-proptest-wave2-runner-worker
description: Implement the core `proptest::strict` runner API and `TestError`→`TestFailure` mapping in `proptest/src/strict.rs`. Launched by the `strict-proptest-wave2` orchestrator as a Phase-1 worker (concurrent with the export worker, before the seed worker); not a direct entry point.
---

# Wave 2 Runner Worker

## Objective

Implement the core `proptest::strict` runner API and failure mapping in `proptest/src/strict.rs`.

## Strict API contract

Build exactly this surface. It is reproduced here so the slice is self-contained; do not depend on any external plan document.

```rust
pub use strict_test_support::TestFailure;       // re-export, do NOT redefine
pub type TestResult = Result<(), TestFailure>;
pub fn strict_default_config() -> crate::test_runner::Config;
pub fn ensure_property<S, F>(strategy: &S, context: &'static str, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
pub fn ensure_property_with_config<S, F>(strategy: &S, context: &'static str, config: Config, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
```

Outcome → `TestFailure` mapping (mirror `strict-test-support`'s `property.rs`; variants are `PropertyFalsified { context: &'static str, report: String }` and `PropertyAborted { context: &'static str, reason: String }`):

```rust
let mut runner = TestRunner::new(config);            // config from strict_default_config(): persistence DISABLED
let outcome = runner.run(strategy, |input| {
    property(input).map_err(|failure| TestCaseError::fail(failure.to_string()))
});
match outcome {
    Ok(()) => Ok(()),
    Err(e @ TestError::Fail(..)) => Err(TestFailure::PropertyFalsified { context, report: e.to_string() }),
    Err(TestError::Abort(reason)) => Err(TestFailure::PropertyAborted { context, reason: reason.to_string() }),
}
```

`strict_default_config` starts from `Config::default()` (preserving `PROPTEST_*` behavior), disables failure persistence, and resolves the RNG seed from `STRICT_TEST_SEED`: unset or unparseable → fixed `0x5EED`; `"random"` → `RngSeed::Random`; `"<integer>"` → that integer. `ensure_property_with_config` uses the caller's `Config` verbatim (it is responsible for its own persistence/seed choices).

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

- `proptest/src/strict.rs`

## Coordination

You share `proptest/src/strict.rs` with the seed worker, which runs *after* you. Land a compiling module with a `#[cfg(test)] mod tests { ... }` block it can extend — don't leave the file in a non-building state. Do not also own `lib.rs`/`Cargo.toml`; the export worker gates and exports the module.

## Required Work

- Implement `strict_default_config`, `ensure_property`, and `ensure_property_with_config` to the contract above.
- Disable failure persistence in the strict config so no `proptest-regressions/` file is written.
- Convert closure failures through `TestCaseError::fail(failure.to_string())` so shrinking still runs.
- Add at least one passing-property and one falsified-property test (the seed/no-persistence tests are the seed worker's slice).

## Verification

- `cargo test -p proptest --features strict-test strict::`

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

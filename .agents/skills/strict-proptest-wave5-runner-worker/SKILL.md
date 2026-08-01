---
name: strict-proptest-wave5-runner-worker
description: Migrate the runner, RNG, and failure-persistence tests in `proptest/src/test_runner/` (`config.rs`, `rng.rs`, `runner.rs`, and `failure_persistence/`) to strict `Result<(), TestFailure>` bodies using `strict_test_support::ensure*` helpers, preserving the checked-in regression files. Launched by the `strict-proptest-wave5` orchestrator as a concurrent worker (all six Wave 5 workers own disjoint partitions and run together); not a direct entry point.
---

# Wave 5 Runner Test Worker

## Objective

Migrate the runner, RNG, and failure-persistence tests to the strict failure vocabulary.

## Strict conversion contract

Apply these mechanical conversions; they are reproduced here so the slice is self-contained. Helpers come from `strict_test_support::ensure*`; the property runner is `proptest::strict::ensure_property` (landed in Wave 2). Each converted test fn returns `Result<(), TestFailure>` and ends in `Ok(())`.

- `assert!(x)` → `ensure(x, "context")?`; `assert_eq!(a, b)` → `ensure_eq(a, b, "context")?`; `assert_ne!(a, b)` → `ensure_ne(a, b, "context")?`.
- `.unwrap()` / `.expect(..)` on `Option` → `ensure_some(opt, "context")?`; on `Result` → `ensure_ok(res, "context")?`.
- `proptest! { ... prop_assert!(...) ... }` → `proptest::strict::ensure_property(&strat, "context", |x| { ensure(...)?; Ok(()) })?`.
- `prop_assume!(cond)` → fold into the strategy as `strat.prop_filter("reason", |x| cond)`, unless the test intentionally verifies legacy macro behavior.

Keep `proptest!`, `prop_assert*`, and `prop_assume!` only in explicit legacy-surface tests; never delete the public macros.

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

- `proptest/src/test_runner/config.rs`
- `proptest/src/test_runner/rng.rs`
- `proptest/src/test_runner/runner.rs`
- `proptest/src/test_runner/failure_persistence`

## Required Work

- Convert the runner, RNG, and failure-persistence test fns to `Result<(), TestFailure>` bodies using `strict_test_support::ensure*` helpers per the conversion contract.
- Keep failure-persistence behavior intact, including the checked-in `proptest-regressions/` files; do not delete or rewrite regression fixtures.
- Convert any `proptest!`/`prop_assert*` runner tests to `proptest::strict::ensure_property`, folding `prop_assume!` preconditions into `Strategy::prop_filter`.
- Do not silence diagnostics by dropping behavior assertions; keep conversions behavior-first.

## Verification

- Run focused `cargo test -p proptest test_runner`.
- Run `cd proptest/test-persistence-location && ./run-tests.sh` if persistence behavior changes.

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

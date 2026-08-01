---
name: strict-proptest-wave5-arbitrary-worker
description: Migrate the arbitrary-impl tests under `proptest/src/arbitrary` and the `proptest/tests/pass` and `proptest/tests/fail` fixtures to strict `Result<(), TestFailure>` bodies and the native `proptest::strict::ensure_property` runner. Launched by the `strict-proptest-wave5` orchestrator as a concurrent worker (all six Wave 5 workers own disjoint partitions and run together); not a direct entry point.
---

# Wave 5 Arbitrary Test Worker

## Objective

Migrate the arbitrary implementation tests and their pass/fail fixtures to the strict failure vocabulary.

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
- Treat pass/fail fixtures as checked-in Rust source, not an `input data` escape hatch. Before adding or preserving a failing fixture, prove full `rustc` integration is the behavior under test; otherwise move the case to parser/token/IR tests, quoted macro input, expansion snapshots, or generated temporary-crate diagnostics.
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

- `proptest/src/arbitrary`
- `proptest/tests/fail`
- `proptest/tests/pass`

## Required Work

- Convert the arbitrary-impl test fns to strict `Result<(), TestFailure>` bodies per the conversion contract.
- Route generated no-panic checks through `proptest::strict::ensure_property` rather than `proptest!`/`prop_assert*`.
- Adjust `proptest/tests/pass` and `proptest/tests/fail` fixtures only as the strict vocabulary requires; add compile-fail coverage only for real strict-forbidden API paths that require compiler-boundary proof, not padding or parser-input convenience.
- Keep incidental fixture syntax idiomatic and single-purpose; unusual syntax that only exercises parsing or field conversion belongs in narrower internal tests.
- Keep conversions behavior-first; add no coverage-only tests.

## Verification

- Run focused `cargo test -p proptest --features strict-test arbitrary`.
- Run `cargo test -p proptest --test attr_macro --features attr-macro` if pass/fail fixtures change.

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

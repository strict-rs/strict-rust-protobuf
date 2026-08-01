---
name: strict-proptest-wave5-derive-worker
description: Migrate the `proptest-derive` tests (`proptest-derive/src`, `proptest-derive/tests`) to strict `Result<(), TestFailure>` helper vocabulary while preserving the nightly-only test requirement and auditing `compiletest_rs` compile-fail cases as full-compiler diagnostics rather than source-hygiene exemptions. Launched by the `strict-proptest-wave5` orchestrator as a concurrent worker (all six Wave 5 workers own disjoint partitions and run together); not a direct entry point.
---

# Wave 5 Derive Test Worker

## Objective

Migrate the `proptest-derive` tests to the strict failure vocabulary.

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
- Treat compile-fail behavior as test-harness behavior, not a source-hygiene exemption. Before adding or preserving a checked-in failing Rust fixture, prove full `rustc` integration is the behavior under test; otherwise move the case to parser/token/IR tests, quoted macro input, expansion snapshots, or generated temporary-crate diagnostics, and keep incidental fixture syntax idiomatic.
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

- `proptest-derive/src`
- `proptest-derive/tests`

## Required Work

- Convert the `proptest-derive` test fns to `Result<(), TestFailure>` bodies using `strict_test_support::ensure*` where practical, per the conversion contract.
- Replace panicking assertions with strict helpers without weakening generated-token or `compiletest_rs` checks.
- Preserve the nightly-only test requirement. Preserve `tests/compile-fail/` cases only when the failure requires full `rustc` integration; move parser, normalization, and expansion intent to `proptest-derive-internal` coverage instead of treating compile-fail fixtures as a blanket home for weird input.
- Keep conversions behavior-first; add no coverage-only tests.

## Verification

- `cargo +nightly test -p proptest-derive`
- `cargo +nightly test -p proptest-derive --features boxed_union`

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

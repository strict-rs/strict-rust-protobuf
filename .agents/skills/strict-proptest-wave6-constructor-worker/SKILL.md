---
name: strict-proptest-wave6-constructor-worker
description: Add typed fallible constructors and validated newtypes in place of panicking invariants across the strategy constructor modules — `proptest/src/strategy/unions.rs`, `collection.rs`, `range_subset.rs`, `bits.rs`, `num/float_samplers.rs`, and `sample.rs`. Launched by the `strict-proptest-wave6` orchestrator as a Phase-1 worker (concurrent with the sync worker, before the error worker); not a direct entry point.
---

# Wave 6 Constructor Worker

## Objective

Replace externally reachable panicking strategy constructors with typed validation.

## Constructor contract

Convert each strategy constructor that panics (`assert!` / `panic!`) on externally reachable invalid input into a typed fallible form — a constructor returning `Result<_, _>` with a typed error, or a validated internal newtype that cannot hold an invalid state. Leave internal invariants no caller can violate as they are.

```rust
// Before: panics on caller-supplied invalid input.
pub fn sized(size: usize) -> Self { assert!(size > 0); /* … */ }

// After: validate up front and surface a typed error (names illustrative).
pub fn try_sized(size: usize) -> Result<Self, SizeError> {
    if size == 0 { return Err(SizeError::Zero); }
    /* … */
}
```

Add one valid-construction test and one invalid-construction test per changed constructor.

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

- `proptest/src/strategy/unions.rs`
- `proptest/src/collection.rs`
- `proptest/src/range_subset.rs`
- `proptest/src/bits.rs`
- `proptest/src/num/float_samplers.rs`
- `proptest/src/sample.rs`

## Coordination

You run in Phase 1, concurrently with the sync worker — your owned files are disjoint from its `arbitrary/_std/sync.rs` and `tests/fail`. The error worker edits `proptest/src/strategy` *after* you, so leave `strategy/unions.rs` building when you finish; the complexity and access workers sweep the whole tree in later phases. Do not touch `test_runner` or `sugar.rs`.

## Required Work

- Introduce typed fallible constructors or validated internal newtypes for invalid externally reachable inputs.
- Add one valid construction test and one invalid construction test for each new fallible constructor.
- Do not hide invalid inputs behind `unwrap`, `expect`, or unreachable panics.

## Verification

- Run focused tests for every touched constructor module.
- Run `cargo build -p proptest --no-default-features --features std` when production APIs change.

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

---
name: strict-proptest-wave6-sync-worker
description: Rework strict-forbidden `std::sync::{Mutex, RwLock, Condvar}` arbitrary impls in `proptest/src/arbitrary/_std/sync.rs` and their compile-fail fixtures under `proptest/tests/fail`. Launched by the `strict-proptest-wave6` orchestrator as a Phase-1 worker (concurrent with the constructor worker); not a direct entry point.
---

# Wave 6 Sync Worker

## Objective

Rework strict-forbidden std lock arbitrary implementations.

## Sync contract

Remove the `Arbitrary` impls for `std::sync::Mutex`, `std::sync::RwLock`, and `std::sync::Condvar` when they cannot be produced without banned panicking internals. Keep `Arbitrary` for channel and non-lock `std::sync` types only where construction is panic-free. Prove each removal with API-level coverage where possible; use compile-fail fixtures under `proptest/tests/fail` only when full compiler integration is the behavior being asserted, such as trait-resolution failure across the public crate boundary.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Treat compile-fail behavior as test-harness behavior, not a source-hygiene exemption. Do not use `input data`, `raw compiler input`, or fixture status to justify non-idiomatic checked-in Rust source; keep any compiler-boundary fixture idiomatic and single-purpose.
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

- `proptest/src/arbitrary/_std/sync.rs`
- `proptest/tests/fail`

## Coordination

You run in Phase 1, concurrently with the constructor worker — your owned files (`arbitrary/_std/sync.rs`, `tests/fail`) are disjoint from its strategy constructor modules. The later complexity and access workers sweep `proptest/src` as a whole, so land `arbitrary/_std/sync.rs` in a building state. Do not edit any strategy module or the runner.

## Required Work

- Remove arbitrary impls for `std::sync::{Mutex, RwLock, Condvar}` if they cannot be represented without banned panicking internals.
- Keep channel and non-lock std sync impls only where they can be constructed safely.
- Add API tests proving strict-forbidden old paths are unavailable where possible; add compile-fail fixtures only for public trait-resolution or compiler-diagnostic behavior that cannot be proven one layer upstream.

## Verification

- Run focused arbitrary tests.
- `cargo test -p proptest --test attr_macro --features attr-macro` if compile fixtures change.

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

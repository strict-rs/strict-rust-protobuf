---
name: strict-proptest-wave2-export-worker
description: Wire the `proptest::strict` module export and the `strict-test` feature boundary in `proptest/Cargo.toml` and `proptest/src/lib.rs`. Launched by the `strict-proptest-wave2` orchestrator as a Phase-1 worker (concurrent with the runner worker); not a direct entry point.
---

# Wave 2 Export Worker

## Objective

Wire the strict module export and the `strict-test` feature boundary.

## Feature/export contract

- `proptest`'s `strict-test` feature is default-on and pulls in `std` plus the optional `strict-test-support` dependency. The strict module must be reachable only when `strict-test` (and therefore `std`) is enabled.
- In `proptest/src/lib.rs`, declare the module as `#[cfg(feature = "strict-test")] pub mod strict;` so it is absent — not broken — in `no_std`/`alloc`-only builds.
- The public surface lives in `strict.rs` (owned by the runner/seed workers): `TestFailure`, `TestResult`, `strict_default_config`, `ensure_property`, `ensure_property_with_config`. Your job is the gate and the module line, not the body.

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

- `proptest/src/lib.rs`
- `proptest/Cargo.toml`

## Coordination

You run concurrently with the runner worker, which owns `proptest/src/strict.rs`. Until that file lands, a `strict-test`-enabled build will not compile — that is expected; the orchestrator integrates and runs the gate after both Phase-1 workers finish. Do not create `strict.rs` yourself.

## Required Work

- Add/confirm the default-enabled `strict-test` feature in `proptest/Cargo.toml`, depending on `std` and the optional `strict-test-support`.
- Export `pub mod strict` only under `#[cfg(feature = "strict-test")]`.
- Re-export `TestFailure` and `TestResult` through `proptest::strict`.
- Add prelude exports only if they do not introduce ambiguity with the legacy property macros.
- Confirm no-default builds do not require `strict-test-support`.

## Verification

- `cargo build -p proptest --no-default-features --features std`
- `cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"`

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

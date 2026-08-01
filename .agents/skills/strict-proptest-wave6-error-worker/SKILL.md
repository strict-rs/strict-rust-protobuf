---
name: strict-proptest-wave6-error-worker
description: Replace ad-hoc `std::io::Error` creation in `proptest/src/test_runner` and `proptest/src/strategy` with typed domain errors that map into the runner error vocabulary. Launched by the `strict-proptest-wave6` orchestrator as a Phase-2 worker (after the constructor and sync workers, before the output worker); not a direct entry point.
---

# Wave 6 Error Worker

## Objective

Replace ad-hoc IO/runtime errors with typed domain errors.

## Error contract

Replace `std::io::Error::new(kind, msg)` and `std::io::Error::other(msg)` construction in library code with a typed domain error whose variants map cleanly onto the runner's existing error vocabulary, so callers keep compiling and replay, fork, timeout, and failure-persistence behavior is unchanged. No `anyhow`; no stringly errors in library code.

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

- `proptest/src/test_runner`
- `proptest/src/strategy`

## Coordination

You run in Phase 2, after the Phase-1 constructor and sync workers land. Your `proptest/src/strategy` scope overlaps the constructor worker's `strategy/unions.rs`, so start only after it has finished and read the current file before editing. You share `proptest/src/test_runner` with the output worker, which runs *after* you in Phase 3 — leave `test_runner` building. Do not edit `sugar.rs`.

## Required Work

- Replace `std::io::Error::new` and `std::io::Error::other` creation paths with typed errors that map into existing runner vocabulary.
- Preserve replay, fork, timeout, and failure-persistence behavior.
- Do not use `anyhow` or stringly ad-hoc errors in library code.

## Verification

- Run focused runner tests.
- Run `cargo build -p proptest --no-default-features --features fork` if fork paths change.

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

---
name: strict-proptest-wave2-seed-worker
description: Cover deterministic strict seed resolution (`STRICT_TEST_SEED`) and persistence-free behavior with tests in `proptest/src/strict.rs`. Launched by the `strict-proptest-wave2` orchestrator as a Phase-2 worker (after the runner worker lands `strict.rs`); not a direct entry point.
---

# Wave 2 Seed Worker

## Objective

Cover strict seed resolution and persistence-free behavior with behavior tests.

## Seed contract

The behavior you are pinning down (implemented by the runner worker in `strict_default_config`): `STRICT_TEST_SEED` unset or unparseable resolves to the fixed seed `0x5EED`; `"random"` resolves to `RngSeed::Random`; `"<integer>"` resolves to that integer seed. A strict run starts from `Config::default()` with failure persistence disabled, so it never writes a `proptest-regressions/` file. These facts are the assertions your tests must encode.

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

You extend `proptest/src/strict.rs` *after* the runner worker has landed it. Read the file first and append your tests to the existing `#[cfg(test)] mod tests` block — do not rewrite the runner worker's API or its tests. If the file is not yet present or does not build, stop and report it (you are running out of order).

## Required Work

- Add behavior tests for unset, `random`, integer, and invalid `STRICT_TEST_SEED` values, asserting the resolution above (including that unset and invalid both map to `0x5EED`).
- Add negative coverage proving a strict run does not write any `proptest-regressions/` file.
- Prefer tests that return `Result<(), TestFailure>` over panicking assertions.

## Verification

- `cargo test -p proptest --features strict-test strict::`

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if `proptest/src/strict.rs` is missing or non-building when you start (the runner worker has not landed yet).
- Stop if satisfying the assignment would require editing `strict-test-support-rs` or removing its wrapper/facade.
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

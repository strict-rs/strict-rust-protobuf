---
name: strict-proptest-wave2-test-worker
description: Verify the integrated native strict runner and the `std` / `no_std` feature matrix for Wave 2. Launched by the `strict-proptest-wave2` orchestrator as the Phase-3 read-only worker (after the runner, seed, and export workers land); not a direct entry point.
---

# Wave 2 Test Worker

## Objective

Verify the integrated native strict runner behavior and feature matrix after the writer workers have landed.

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

- Read-only by default. Make no file edits unless the orchestrator explicitly grants a narrow owned path. You report evidence; you do not fix — surface failures back to the writer workers through the orchestrator.

## Required Work

- Run the Wave 2 test gate after the sibling edits have integrated.
- Run at least one `std` and one `no_std alloc` build to prove the strict harness is feature-gated (present with `strict-test`, absent in `no_std`).
- Report failures with the exact command and the first relevant error, naming the likely owning worker.

## Verification

- `cargo test -p proptest --features strict-test strict::`
- `cargo build -p proptest --no-default-features --features std`
- `cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"`

## Stop Conditions

- Stop if a failure's correct fix requires editing a file outside your read-only scope (report it to the orchestrator instead of fixing it).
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

---
name: strict-proptest-wave1-lint-worker
description: Align `clippy.toml` helper comments to name `proptest::strict::ensure_property` (creating `clippy.toml` if absent), without touching dependency or wrapper code. Launched by the `strict-proptest-wave1` orchestrator as a Phase-1 worker (concurrent with the manifest worker); not a direct entry point.
---

# Wave 1 Lint Worker

## Objective

Point the `clippy.toml` helper comments at the native strict destination API, creating `clippy.toml` if it does not yet exist.

## Lint comment contract

Produce exactly this; it is reproduced here so the slice is self-contained.

- `clippy.toml` does not exist yet — create it. Its helper comments must name `proptest::strict::ensure_property` as the intended destination API.
- They must **not** point users at `strict_test_support::ensure_property`: that external wrapper's cleanup is deferred and out of scope for this repo. Keep any comment that mentions the wrapper framed as the deferred path, not the destination.
- The native `proptest::strict::ensure_property` does not exist until a later wave; the comment names where it will live, it does not assert it exists today.
- Preserve lint strength: do not remove macro bans, do not add `allow-invalid = true`, and do not weaken or downgrade lint levels.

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

- `clippy.toml`

## Required Work

- Create `clippy.toml` with helper comments that name `proptest::strict::ensure_property` as the intended native destination.
- Do not name `strict_test_support::ensure_property` as the destination; keep `strict-test-support` wrapper cleanup framed as deferred and out of scope.
- Do not remove macro bans, do not add `allow-invalid = true`, and do not weaken lint levels.

## Verification

- `cargo metadata --no-deps --format-version 1`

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

---
name: strict-proptest-wave6-access-worker
description: Replace unchecked indexing, slicing, `slice::swap`, and `chunks` with checked access across the whole `proptest/src` tree. Launched by the `strict-proptest-wave6` orchestrator as a Phase-5 worker that runs alone and last (the final checked-access sweep over the tree); not a direct entry point.
---

# Wave 6 Access Worker

## Objective

Replace unchecked indexing, slicing, swaps, and chunks with checked behavior.

## Checked-access contract

Replace each unchecked operation in compiled code with a checked equivalent that returns or propagates an error instead of panicking:

- `slice[i]` / `vec[i]` → `slice.get(i)` (or `get_mut`) with an explicit error or early return.
- panicking range slices `s[a..b]` → `s.get(a..b)`.
- `slice::swap(i, j)` → swap only after both indices are bounds-checked.
- `chunks(n)` where `n` may be `0` → guard `n` first, or use a validated iterator.

Add one in-bounds test and one out-of-bounds/error-path test per replacement.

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

- `proptest/src`

## Coordination

You run alone and last, in Phase 5. Because you own the whole `proptest/src` tree, you conflict with every other worker and cannot run concurrently with any of them; all of Phases 1–4 must have landed first. Read each file before editing — it already carries the constructor, sync, error, output, and complexity changes. This is the final checked-access sweep; do not revert earlier workers' edits.

## Required Work

- Replace compiled-code `[]`, panicking slice methods, `slice::swap`, and unchecked chunk patterns with checked helpers or validated iterators.
- Add in-bounds and out-of-bounds/error-path tests for each replacement.
- Keep `std_facade` imports for allocated or std types outside test-only code.

## Verification

- Run focused tests for touched modules.
- `cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"` if core code changes.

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

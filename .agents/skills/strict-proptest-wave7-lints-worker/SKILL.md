---
name: strict-proptest-wave7-lints-worker
description: Opt every prepared workspace member into `lints.workspace = true` and close lint-policy residuals across the workspace and per-crate `Cargo.toml` manifests plus `clippy.toml`. Launched by the `strict-proptest-wave7` orchestrator as a Phase-1 worker (concurrent with the docs worker); not a direct entry point.
---

# Wave 7 Lints Worker

## Objective

Opt every structurally aligned workspace member into the shared workspace lints and close the lint-policy residuals, without weakening any level or suppressing any diagnostic.

## Lint-closure contract

Build exactly this closure; it is reproduced here so the slice is self-contained. The four members — `proptest`, `proptest-macro`, `proptest-derive`, `proptest-state-machine` — each opt in by adding `lints.workspace = true` to their `Cargo.toml`, inheriting the shared `[workspace.lints]` table from the root `Cargo.toml`. The `clippy.toml` thresholds and that workspace lints table are the policy.

- Opt in a member *only once its code is structurally aligned* with the policy and the clippy gate passes for it. Verify each opt-in before moving to the next member.
- Do not weaken a lint level or a `clippy.toml` threshold, and do not add broad `#[allow]`/`#[expect]`, downgrades, or suppressions to make a member pass. If a member still trips the policy, leave it un-opted and report the exact diagnostics rather than silencing them — the prior waves own those structural fixes.
- `clippy.toml` helper comments may point at the strict surface (`proptest::strict::ensure_property`); finalize them to reflect the implemented API only.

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

- `Cargo.toml`
- `proptest/Cargo.toml`
- `proptest-macro/Cargo.toml`
- `proptest-derive/Cargo.toml`
- `proptest-state-machine/Cargo.toml`
- `clippy.toml`

## Required Work

- Add `lints.workspace = true` to each member's `Cargo.toml`, one member at a time, only after that member is structurally aligned and its clippy run is clean.
- Finalize the shared `[workspace.lints]` table in the root `Cargo.toml` and the `clippy.toml` thresholds as policy; do not weaken a level or threshold to make a member pass.
- Do not add broad `#[allow]`/`#[expect]`, lint downgrades, or suppressions. If a member still trips the policy, leave it un-opted and report the exact diagnostics.
- Audit lint-triggering test fixtures one layer upstream: if a non-idiomatic checked-in `.rs` fixture is merely convenient input data, move that intent into parser/token/IR tests, expansion snapshots, or generated temporary-crate diagnostics rather than adding allowances or excluding the file.
- Update lint-policy comments only to reflect implemented strict APIs (e.g. `proptest::strict::ensure_property`).

## Verification

- `cargo +nightly clippy --workspace --all-targets --all-features`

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

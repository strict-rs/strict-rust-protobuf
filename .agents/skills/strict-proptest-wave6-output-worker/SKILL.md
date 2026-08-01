---
name: strict-proptest-wave6-output-worker
description: Replace direct `println!`/`eprintln!` diagnostics in `proptest/src/test_runner` and `proptest/src/sugar.rs` with structured runner messages or `log`-based diagnostics. Launched by the `strict-proptest-wave6` orchestrator as a Phase-3 worker (after the error worker, with which it shares `test_runner`); not a direct entry point.
---

# Wave 6 Output Worker

## Objective

Replace direct stdout/stderr diagnostics with structured runtime messages.

## Diagnostics contract

Replace `println!` / `eprintln!` used for runtime diagnostics with structured runner messages or `log`-based macros (`log::warn!` / `log::info!`), changing only the delivery mechanism — keep every piece of user-observable information. Cover representative diagnostic paths with capture or behavior tests.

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
- `proptest/src/sugar.rs`

## Coordination

You run in Phase 3, after the error worker. You share `proptest/src/test_runner` with it, so read the current file before editing and do not revert its typed-error changes. The complexity and access workers sweep the tree in Phases 4–5, after you. Do not edit `proptest/src/strategy`.

## Required Work

- Replace direct `println!` and `eprintln!` diagnostics with structured runner messages or logging where runtime output is behavior.
- Do not remove user-observable diagnostic information merely to satisfy lint policy.
- Add behavior tests or capture tests for representative diagnostic paths.

## Verification

- Run focused runner or macro tests for touched paths.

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

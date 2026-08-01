---
name: strict-proptest-wave4-examples-worker
description: Migrate the `state_machine_echo_server` and `state_machine_heap` examples and `proptest-state-machine/CHANGELOG.md` to the strict result vocabulary so they compile against the result-returning state-machine APIs. Launched by the `strict-proptest-wave4` orchestrator as a Phase-1 worker (concurrent with the expansion worker, disjoint from every other slice); not a direct entry point.
---

# Wave 4 Examples Worker

## Objective

Migrate the two state-machine examples to the strict result vocabulary so they compile against the result-returning `StateMachineTest` APIs, and record the breaking change in the crate changelog.

## Strict vocabulary anchor

The examples implement `StateMachineTest`, whose methods now return strict results: `apply` returns `Result<Self::SystemUnderTest, proptest::strict::TestFailure>`, and `check_invariants`/`teardown` return `proptest::strict::TestResult` (`Result<(), proptest::strict::TestFailure>`). In-example post-condition and invariant checks that previously panicked (`assert!`, `assert_eq!`, `prop_assert!`) must instead produce a `TestFailure` — use the `strict_test_support::ensure*` helpers and return/`?`-propagate their result. `prop_state_machine!` now expands to a `#[test] fn -> proptest::strict::TestResult`, so example tests driven through it return that type.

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

- `proptest-state-machine/examples/state_machine_echo_server.rs`
- `proptest-state-machine/examples/state_machine_heap.rs`
- `proptest-state-machine/CHANGELOG.md`

## Required Work

- Update both examples to compile against the strict result-returning state-machine APIs: `apply` returns `Result<SystemUnderTest, TestFailure>`, `check_invariants`/`teardown` return `proptest::strict::TestResult`.
- Replace panicking post-condition/invariant checks with `strict_test_support::ensure*` helpers, propagating their `TestResult`.
- Add an `## Unreleased` Breaking Changes note in `proptest-state-machine/CHANGELOG.md` for the result-returning state-machine behavior.
- Keep the worked-example narrative and modeling intact; only change the result/assertion vocabulary.

## Verification

- `cargo test -p proptest-state-machine`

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

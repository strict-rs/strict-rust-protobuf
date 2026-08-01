---
name: strict-proptest-wave4-behavior-worker
description: Add positive (a passing model still generates, applies, and shrinks transition sequences) and negative (an intentionally failing model returns the minimal `PropertyFalsified` sequence) state-machine coverage in `proptest-state-machine/src/strategy.rs` and `proptest-state-machine/src/test_runner.rs`. Launched by the `strict-proptest-wave4` orchestrator as a Phase-3 worker (after the trait worker lands); not a direct entry point.
---

# Wave 4 Behavior Worker

## Objective

Add dual-polarity behavior coverage for the strict state-machine runner: a passing model still generates/applies/shrinks transition sequences, and an intentionally failing model returns `TestFailure::PropertyFalsified` carrying the minimal failing transition sequence.

## Behavior anchor

The behavior you are pinning down (implemented by the expansion and trait workers): `prop_state_machine!` expands to a `#[test] fn -> proptest::strict::TestResult` that runs `sequential_strategy(size)` through `proptest::strict::ensure_property`, and the `StateMachineTest` methods propagate `TestFailure`. `proptest::strict::TestResult` is `Result<(), proptest::strict::TestFailure>`; the falsified variant is `TestFailure::PropertyFalsified { context: &'static str, report: String }`.

- Positive: drive a passing model through the strict path (or `test_sequential` directly) and assert it returns `Ok(())`, and that the existing shrink/seen-counter machinery still produces and minimizes sequences (mirror the in-crate `find_simplest_failure` / shrink tests that thread the `(initial_state, transitions, seen_counter)` triple by hand).
- Negative: define a model that fails past a threshold, run it through `ensure_property`, and assert the result is `Err(TestFailure::PropertyFalsified { .. })` whose minimized transition sequence is the expected shortest failing one (the seen-transition optimization plus delete/simplify shrinking should land on the minimal case).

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

- `proptest-state-machine/src/strategy.rs`
- `proptest-state-machine/src/test_runner.rs`

## Coordination

You share `proptest-state-machine/src/strategy.rs` and `proptest-state-machine/src/test_runner.rs` with the `expansion-worker` and `trait-worker`, both of which run before you. Read both files first and append your tests to the existing `#[cfg(test)]` modules — do not rewrite the migrated macro, the `test_sequential` driver, or the trait methods. If the `StateMachineTest` methods do not yet return/propagate `TestFailure` when you start, the trait worker has not landed — stop and report (you are running out of order).

## Required Work

- Add positive coverage proving a passing model still generates, applies, and shrinks transition sequences and yields `Ok(())`.
- Add negative coverage proving an intentional model failure returns `TestFailure::PropertyFalsified` with the minimal failing transition sequence after shrinking.
- Model invalid or rejected transitions as strategy filtering / preconditions, not `prop_assume!`.
- Prefer tests that return `Result<(), TestFailure>` over panicking assertions.

## Verification

- `cargo test -p proptest-state-machine`

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if the `StateMachineTest` methods do not yet return/propagate `TestFailure` when you start (the trait worker has not landed).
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

---
name: strict-proptest-wave4-trait-worker
description: Propagate `TestFailure` through the `StateMachineTest` methods (`apply`, `check_invariants`, `teardown`, `test_sequential`) in `proptest-state-machine/src/test_runner.rs` and the in-crate callers in `proptest-state-machine/src/strategy.rs`. Launched by the `strict-proptest-wave4` orchestrator as a Phase-2 worker (after the expansion worker lands `test_runner.rs`, before the behavior worker); not a direct entry point.
---

# Wave 4 Trait Worker

## Objective

Thread `TestFailure` through the `StateMachineTest` trait methods and the `test_sequential` driver so a failing check returns or propagates `TestFailure` instead of panicking, and fix the in-crate callers in `strategy.rs`.

## Failure-propagation contract

Build exactly this propagation. It is reproduced here so the slice is self-contained; do not depend on any external plan document. `proptest::strict::TestResult` is `Result<(), proptest::strict::TestFailure>`, and `TestFailure` carries `PropertyFalsified`/`PropertyAborted`. Change the `StateMachineTest` methods to return/propagate it:

```rust
fn apply(
    state: Self::SystemUnderTest,
    ref_state: &<Self::Reference as ReferenceStateMachine>::State,
    transition: <Self::Reference as ReferenceStateMachine>::Transition,
) -> Result<Self::SystemUnderTest, proptest::strict::TestFailure>;

fn check_invariants(
    state: &Self::SystemUnderTest,
    ref_state: &<Self::Reference as ReferenceStateMachine>::State,
) -> proptest::strict::TestResult { Ok(()) }

fn teardown(
    state: Self::SystemUnderTest,
    ref_state: <Self::Reference as ReferenceStateMachine>::State,
) -> proptest::strict::TestResult { Ok(()) }

fn test_sequential(
    config: Config,
    ref_state: <Self::Reference as ReferenceStateMachine>::State,
    transitions: Vec<<Self::Reference as ReferenceStateMachine>::Transition>,
    seen_counter: Option<Arc<AtomicUsize>>,
) -> proptest::strict::TestResult;
```

The `test_sequential` driver threads results with `?`: `init_test`, then `Self::check_invariants(&concrete_state, &ref_state)?` on the initial state, then per transition — bump `seen_counter` if `Some` *before* applying, advance the model (`Reference::apply`), `concrete_state = Self::apply(concrete_state, &ref_state, transition)?`, then `Self::check_invariants(&concrete_state, &ref_state)?` — and finally `Self::teardown(concrete_state, ref_state)?; Ok(())`. Keep the seen-counter increment and the `std`-gated verbose logging intact.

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

You share `proptest-state-machine/src/test_runner.rs` with the `expansion-worker` (Phase 1, runs before you) and the `behavior-worker` (Phase 3, runs after you), and share `proptest-state-machine/src/strategy.rs` with the behavior worker. Read both files first and adapt to the expansion worker's landed changes — `test_sequential` should already return `proptest::strict::TestResult` and the macro arms should already call `ensure_property`; build on them, do not rewrite the macro. If `test_sequential` does not yet return `TestResult` when you start, the expansion worker has not landed — stop and report (you are running out of order). Append; do not revert sibling edits.

## Required Work

- Change `StateMachineTest::apply` to return `Result<Self::SystemUnderTest, TestFailure>`, and `check_invariants`/`teardown` to return `proptest::strict::TestResult`, with default bodies returning `Ok(())`.
- Update the `test_sequential` driver to `?`-propagate `apply`/`check_invariants`/`teardown` and return `Ok(())`, preserving the seen-counter increment, the model-before-SUT ordering, and the verbose logging.
- Update the in-crate `strategy.rs` callers and any `StateMachineTest` impls/test helpers (e.g. the manual `find_simplest_failure` driver) to the new result-returning signatures.
- Keep the public modeling concepts intact; if a breaking signature change is unavoidable, implement it deliberately and document it in the final report.

## Verification

- `cargo test -p proptest-state-machine`

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if `test_sequential` does not yet return `proptest::strict::TestResult` when you start (the expansion worker has not landed).
- Stop if satisfying the assignment would require editing `strict-test-support-rs` or removing its wrapper/facade.
- Stop if preserving `no_std` would require changing `strict-test-support-rs`.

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

---
name: strict-proptest-wave4-expansion-worker
description: Migrate the `prop_state_machine!` expansion in `proptest-state-machine/src/test_runner.rs` to emit ordinary `#[test]` functions that run transition sequences through `proptest::strict::ensure_property`. Launched by the `strict-proptest-wave4` orchestrator as a Phase-1 worker (concurrent with the examples worker, before the trait and behavior workers); not a direct entry point.
---

# Wave 4 Expansion Worker

## Objective

Migrate `prop_state_machine!` so it expands to an ordinary `#[test]` function returning `proptest::strict::TestResult` that runs the generated transition sequence through `proptest::strict::ensure_property`, instead of a `proptest!` block.

## Expansion contract

Build exactly this expansion shape. It is reproduced here so the slice is self-contained; do not depend on any external plan document.

Both macro arms — the plain arm and the `#![proptest_config($config)]` arm — emit, per declared test:

```rust
$(#[$meta])*       // includes the caller's #[test]
fn $test_name() -> ::proptest::strict::TestResult {
    let strategy =
        <<$test as $crate::StateMachineTest>::Reference as $crate::ReferenceStateMachine>::sequential_strategy($size);
    ::proptest::strict::ensure_property(
        &strategy,
        stringify!($test_name),
        |(initial_state, transitions, seen_counter)| {
            <$test as $crate::StateMachineTest>::test_sequential(
                config, initial_state, transitions, seen_counter,
            )
        },
    )
}
```

`config` is the per-arm `Config` computed exactly as today: `$config.__sugar_to_owned()` in the `#![proptest_config(...)]` arm, `::proptest::test_runner::Config::default()` in the plain arm (it now feeds only `test_sequential`'s verbose logging, since `ensure_property` builds its own strict runner). The sequential strategy's value is the triple `(initial_state, transitions, seen_counter)` with `seen_counter: Option<Arc<AtomicUsize>>`, consumed by reference. `ensure_property` is `fn ensure_property<S: Strategy, F: Fn(S::Value) -> TestResult>(strategy: &S, context: &'static str, property: F) -> TestResult`.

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

- `proptest-state-machine/src/test_runner.rs`

## Coordination

You own `proptest-state-machine/src/test_runner.rs` and run first (Phase 1), concurrently with the disjoint `examples-worker`. The `trait-worker` (Phase 2) and `behavior-worker` (Phase 3) extend this same file after you, so leave it building: rewrite the macro arms to the strict `#[test]` shape and change `test_sequential` to return `proptest::strict::TestResult` (return `Ok(())` for now). Leave the `apply`/`check_invariants`/`teardown` trait-method bodies and signatures for the trait worker, and do not touch `proptest-state-machine/src/strategy.rs`. If `test_sequential` already returns `TestResult` when you start, a sibling has run ahead of you — stop and report.

## Required Work

- Rewrite both `prop_state_machine!` arms to expand to a `#[test] fn -> ::proptest::strict::TestResult` that builds `sequential_strategy($size)` and runs it through `::proptest::strict::ensure_property`, binding the `(initial_state, transitions, seen_counter)` triple in the property closure.
- Change `test_sequential`'s return type to `proptest::strict::TestResult`, returning `Ok(())` on success so the file builds; preserve the per-arm `config` threading and the `seen_counter` increment per applied transition.
- Keep the macro hygienic (no new imports leaked into the caller) and both arms (`#![proptest_config(...)]` and plain) covered.
- Do not use `proptest!`, `prop_assert*`, or `prop_assume!` in the generated expansion.

## Verification

- `cargo test -p proptest-state-machine`

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if `test_sequential` already returns `proptest::strict::TestResult` when you start (a sibling ran out of order).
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

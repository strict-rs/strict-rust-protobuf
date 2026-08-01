---
name: strict-proptest-wave4
description: Implement Wave 4 of the strict Proptest migration — run generated state-machine transition sequences through the native strict property runner. Use when migrating `prop_state_machine!` to emit ordinary `#[test]` functions returning `proptest::strict::TestResult`, propagating `TestFailure` through `StateMachineTest` (`apply`, `check_invariants`, `teardown`, `test_sequential`), preserving transition shrinking and the seen-transition optimization, migrating the state-machine examples, dual-polarity behavior tests, and the fourth wave commit. Launched by the orchestrator after Wave 3 lands.
---

# Strict Proptest Wave 4

## Objective

Make `prop_state_machine!` expand to ordinary `#[test]` functions that run transition sequences through `proptest::strict`, and thread `TestFailure` through the state-machine test traits — instead of expanding to a `proptest!` block and panicking on failure. This wave changes the `proptest-state-machine` crate only; it consumes the `proptest::strict` runner built in Wave 2.

## State-machine strict contract

This is the contract for what this wave produces and the `proptest::strict` surface it consumes. It is reproduced here so the wave is self-contained; do not rely on any external plan document.

`prop_state_machine!` currently expands to a `proptest! { ... }` block whose argument binds the sequential strategy's value triple and whose body calls `test_sequential`. This wave changes both macro arms to expand to an ordinary `#[test]` function that returns `proptest::strict::TestResult`, builds the transition strategy directly, and runs it through the strict runner:

```rust
#[test]
fn <name>() -> ::proptest::strict::TestResult {
    let strategy =
        <<TestType as StateMachineTest>::Reference as ReferenceStateMachine>::sequential_strategy(<size>);
    ::proptest::strict::ensure_property(
        &strategy,
        stringify!(<name>),
        |(initial_state, transitions, seen_counter)| {
            <TestType as StateMachineTest>::test_sequential(
                config, initial_state, transitions, seen_counter,
            )
        },
    )
}
```

where `config` is the macro's per-arm `Config` (the `#![proptest_config(...)]` value via `__sugar_to_owned()`, or `Config::default()` in the plain arm), exactly as the legacy arms compute it today — it now feeds only `test_sequential`'s `std`-gated verbose logging, because `ensure_property` builds its own strict runner internally.

The `proptest::strict` surface this consumes (built by Wave 2, behind `proptest`'s default-on `strict-test` feature, `std`-only) is:

```rust
pub use strict_test_support::TestFailure;       // PropertyFalsified / PropertyAborted
pub type TestResult = Result<(), TestFailure>;
pub fn ensure_property<S, F>(strategy: &S, context: &'static str, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
```

`TestFailure` carries the two variants the runner maps onto: `PropertyFalsified { context: &'static str, report: String }` and `PropertyAborted { context: &'static str, reason: String }`. The sequential strategy's `Strategy::Value` is the triple `(State, Vec<Transition>, Option<Arc<AtomicUsize>>)`, so the property closure binds `(initial_state, transitions, seen_counter)`.

The `StateMachineTest` trait methods change so a failing check returns or propagates `TestFailure` instead of panicking: `apply` returns `Result<Self::SystemUnderTest, TestFailure>`, `check_invariants` and `teardown` return `proptest::strict::TestResult`, and the `test_sequential` driver returns `TestResult` and `?`-propagates them. Preserve transition shrinking (the bit-set delete/simplify phases) and the seen-transition optimization (the `seen_counter` bumped once per applied transition that drops never-executed transitions on the first shrink), and keep the public modeling concepts `ReferenceStateMachine` and `StateMachineTest`. An intentionally failing model must yield `TestFailure::PropertyFalsified` carrying the minimal failing transition sequence after shrinking.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Preserve `no_std` and `alloc` behavior by gating strict test APIs in `proptest`; do not require changes in `strict-test-support-rs`.
- Keep public legacy macros available during this initiative unless the current wave explicitly changes a generated strict path. Internal migrated tests should stop using `proptest!`, `prop_assert*`, and `prop_assume!` except for explicit legacy-surface tests.
- Use real behavior tests with positive and negative polarity. Do not add tests that exist only to improve coverage numbers.
- Run `cargo +nightly fmt --all` when implementation edits are made. Do not substitute check-only formatting.

## Subagent launch protocol

Each worker runs as a *subagent*: a separate agent that inherits this conversation's full context — the plan, the wave contract, these hard rules — and is handed a self-contained prompt for one owned slice. The launch mechanism differs per harness; the intent is identical: a full-context fork, bounded to its owned files, that never commits.

- Claude Code: launch with the `Agent` tool, `subagent_type: "fork"` (the fork inherits full history). One `Agent` call per worker; put concurrent workers in a single message so they run in parallel.
- Codex: launch a subagent with `fork_context: true`. Do not set `model`, `reasoning_effort`, or `service_tier` unless the user explicitly asks; omit `agent_type` for full-history forks unless the tool contract requires it.
- Spawn subagents only for the current wave's listed worker skills.
- Hand each worker a self-contained prompt naming: its worker skill path, its owned write scope, the forbidden edits, its verification command, and the handoff fields it must return.
- Keep at most six active subagents.
- Workers never stage or commit. Only the orchestrator commits, once, at the wave boundary.

## File ownership & concurrency

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. `expansion-worker`, `trait-worker`, and `behavior-worker` all own `proptest-state-machine/src/test_runner.rs` (and the trait and behavior workers also share `proptest-state-machine/src/strategy.rs`), so those three cannot run together; `examples-worker` is disjoint from all of them. Launch in phases:

- Phase 1 (concurrent — disjoint files): `strict-proptest-wave4-expansion-worker` (owns `proptest-state-machine/src/test_runner.rs`) and `strict-proptest-wave4-examples-worker` (owns `proptest-state-machine/examples/state_machine_echo_server.rs`, `proptest-state-machine/examples/state_machine_heap.rs`, `proptest-state-machine/CHANGELOG.md`).
- Phase 2 (after Phase 1 lands `test_runner.rs`): `strict-proptest-wave4-trait-worker` extends `proptest-state-machine/src/test_runner.rs` and `proptest-state-machine/src/strategy.rs` to propagate `TestFailure` through the trait methods.
- Phase 3 (after the trait worker lands): `strict-proptest-wave4-behavior-worker` adds dual-polarity tests in the same two files.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave4-expansion-worker` — migrate `prop_state_machine!` expansion to emit strict `#[test]` fns in `proptest-state-machine/src/test_runner.rs`.
- `strict-proptest-wave4-trait-worker` — propagate `TestFailure` through `StateMachineTest`'s `apply`/`check_invariants`/`teardown`/`test_sequential` in `proptest-state-machine/src/strategy.rs` and `proptest-state-machine/src/test_runner.rs`.
- `strict-proptest-wave4-behavior-worker` — dual-polarity state-machine behavior coverage in the same two files.
- `strict-proptest-wave4-examples-worker` — migrate the state-machine examples and changelog to the strict result vocabulary.

## Required Work

- Migrate `prop_state_machine!` so both arms expand to an ordinary `#[test]` function returning `proptest::strict::TestResult`, build the sequential transition strategy directly, and pass it to `proptest::strict::ensure_property`.
- Change `StateMachineTest::apply`, `check_invariants`, `teardown`, and `test_sequential` to return or propagate `TestFailure` instead of panicking.
- Preserve transition shrinking, the seen-transition optimization, and the public modeling concepts (`ReferenceStateMachine`, `StateMachineTest`).
- Add dual-polarity coverage: a passing model still generates, applies, and shrinks transition sequences; an intentionally failing model yields `TestFailure::PropertyFalsified` carrying the minimal failing transition sequence.
- Migrate the `state_machine_heap` and `state_machine_echo_server` examples to the strict result vocabulary and record the breaking change in `proptest-state-machine/CHANGELOG.md`.

## Verification Gate

- `cargo test -p proptest-state-machine`

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- Before committing, keep `AGENTS.md` truthful: `prop_state_machine!` now emits `#[test]` functions returning `proptest::strict::TestResult` and `StateMachineTest` methods propagate `TestFailure`, so record that landed fact in `proptest-state-machine/AGENTS.md` and `proptest-state-machine/src/AGENTS.md` per the `strict-proptest-agents-md` skill. Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, or "the migration". Audit: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" proptest-state-machine/AGENTS.md proptest-state-machine/src/AGENTS.md` must return nothing.
- Suggested subject: `feat(state-machine)!: run transitions through the strict runner`.
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

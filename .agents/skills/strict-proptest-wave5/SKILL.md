---
name: strict-proptest-wave5
description: Migrate the workspace's internal tests to the strict failure vocabulary — `Result<(), TestFailure>` bodies built from `strict_test_support::ensure*` helpers and `proptest::strict::ensure_property`, replacing panicking assertions (`assert!`, `unwrap`, `expect`) and the legacy property macros (`proptest!`, `prop_assert!`, `prop_assume!`). Use when converting core-strategy, runner, arbitrary, macro, derive, or state-machine tests to result-returning strict tests and making the fifth wave commit. Launched by the orchestrator after Wave 4 lands.
---

# Strict Proptest Wave 5

## Objective

Migrate the workspace's internal test suites to the strict failure vocabulary: each converted test body returns `Result<(), TestFailure>` built from `strict_test_support::ensure*` helpers and `proptest::strict::ensure_property`, replacing panicking assertions and the legacy property macros. This wave changes test internals only — it adds no public API and changes no production behavior merely to satisfy a test. Every conversion is behavior-first; no coverage-only tests.

## Strict conversion contract

These are the mechanical conversions this wave applies everywhere. They are reproduced here so the wave is self-contained; do not rely on any external plan document. The strict helpers come from the external `strict-test-support` crate (`strict_test_support::ensure*`); the native property runner is `proptest::strict::ensure_property`, landed in Wave 2. Each converted test fn returns `Result<(), TestFailure>` and ends in `Ok(())`.

Panicking assertions → strict helpers:

- `assert!(x)` → `ensure(x, "context")?`
- `assert_eq!(a, b)` → `ensure_eq(a, b, "context")?`
- `assert_ne!(a, b)` → `ensure_ne(a, b, "context")?`
- `.unwrap()` / `.expect(..)` on `Option` → `ensure_some(opt, "context")?`
- `.unwrap()` / `.expect(..)` on `Result` → `ensure_ok(res, "context")?`

Legacy property macros → native strict runner:

- `proptest! { ... prop_assert!(...) ... }` → `proptest::strict::ensure_property(&strat, "context", |x| { ensure(...)?; Ok(()) })?`
- `prop_assume!(cond)` precondition → fold into the strategy as `strat.prop_filter("reason", |x| cond)`, unless the test intentionally verifies legacy macro behavior.

Keep `proptest!`, `prop_assert*`, and `prop_assume!` only in explicit legacy-surface tests that exercise those macros on purpose; never delete the public macros themselves.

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

## Subagent launch protocol

Each worker runs as a *subagent*: a separate agent that inherits this conversation's full context — the plan, the wave contract, these hard rules — and is handed a self-contained prompt for one owned slice. The launch mechanism differs per harness; the intent is identical: a full-context fork, bounded to its owned files, that never commits.

- Claude Code: launch with the `Agent` tool, `subagent_type: "fork"` (the fork inherits full history). One `Agent` call per worker; put concurrent workers in a single message so they run in parallel.
- Codex: launch a subagent with `fork_context: true`. Do not set `model`, `reasoning_effort`, or `service_tier` unless the user explicitly asks; omit `agent_type` for full-history forks unless the tool contract requires it.
- Spawn subagents only for the current wave's listed worker skills.
- Hand each worker a self-contained prompt naming: its worker skill path, its owned write scope, the forbidden edits, its verification command, and the handoff fields it must return.
- Keep at most six active subagents.
- Workers never stage or commit. Only the orchestrator commits, once, at the wave boundary.

## File ownership & concurrency

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. Before launching, group this wave's workers by owned-file disjointness:

- Workers whose owned files are disjoint run concurrently.
- Workers that share any owned file run sequentially (one fork completes and its edits land before the next starts on that file), or each gets its own git worktree and the orchestrator merges the results.
- A read-only verification worker runs last, after the writers have landed.

Safe concurrency groups for this wave:

- Phase 1 (concurrent — every worker owns a disjoint partition): `strict-proptest-wave5-core-worker` (core strategy modules), `strict-proptest-wave5-runner-worker` (`proptest/src/test_runner/`), `strict-proptest-wave5-arbitrary-worker` (`proptest/src/arbitrary` + `proptest/tests`), `strict-proptest-wave5-macro-worker` (`proptest-macro/src`), `strict-proptest-wave5-derive-worker` (`proptest-derive`), `strict-proptest-wave5-state-worker` (`proptest-state-machine`). No partition overlaps another, so all six launch together in a single phase — exactly the six-subagent cap — and no worker needs a Coordination note.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave5-core-worker` — core strategy module tests (`array`, `bits`, `bool`, `char`, `collection`, `num`, `option`, `range_subset`, `result`, `sample`, `string`, `tuple`, `strategy/`).
- `strict-proptest-wave5-runner-worker` — runner, RNG, and failure-persistence tests under `proptest/src/test_runner/`.
- `strict-proptest-wave5-arbitrary-worker` — arbitrary-impl tests plus the `proptest/tests/pass` and `proptest/tests/fail` fixtures.
- `strict-proptest-wave5-macro-worker` — `proptest-macro` internal tests.
- `strict-proptest-wave5-derive-worker` — `proptest-derive` tests (nightly).
- `strict-proptest-wave5-state-worker` — state-machine tests and examples.

## Required Work

- Convert internal test functions from `assert*`, `panic!`, `unwrap`, `expect`, `println!`, and `eprintln!` to `Result<(), TestFailure>` bodies using `strict_test_support::ensure*` helpers, ending in `Ok(())`.
- Convert internal property tests from `proptest!`/`prop_assert*` to `proptest::strict::ensure_property`, folding `prop_assume!` preconditions into `Strategy::prop_filter`.
- Leave `proptest!`, `prop_assert*`, and `prop_assume!` in place only where a test deliberately exercises the legacy macro surface; never delete the public macros.
- Keep every conversion behavior-first; do not add tests that exist only to raise coverage, and do not change production code merely to satisfy a test.

## Verification Gate

- Per-partition focused tests first: `cargo test -p proptest --features strict-test <module>` for touched core and arbitrary modules; `cargo test -p proptest test_runner` for runner tests (`cd proptest/test-persistence-location && ./run-tests.sh` if persistence changed); `cargo test -p proptest --test attr_macro --features attr-macro` if pass/fail fixtures changed.
- Then the full set: `cargo test -p proptest`, `cargo test -p proptest-macro`, `cargo +nightly test -p proptest-derive`, `cargo test -p proptest-state-machine`.

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- This wave changes test internals only — no new module, public API, or build/test command — so it usually needs no `AGENTS.md` change. Update an `AGENTS.md` only if a documented testing convention actually changed (for example, a command in a "Build, test, lint" section); follow the `strict-proptest-agents-md` skill. Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, waves, or "the migration". If you touched any `AGENTS.md`, audit it: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" <file>` must return nothing.
- Suggested subject: `test(workspace): migrate internal tests to strict failure vocabulary`.
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

---
name: strict-proptest-wave2
description: Implement Wave 2 of the strict Proptest migration — the native `proptest::strict` property runner. Use when adding the `strict` module behind the default-on `strict-test` feature, deterministic strict seed handling, persistence-free property execution, `TestError`→`TestFailure` mapping, dual-polarity tests, and the second wave commit. Launched by the orchestrator after Wave 1 lands.
---

# Strict Proptest Wave 2

## Objective

Add the native strict property runner inside `proptest` so tests can run a strategy and get back `Result<(), TestFailure>` instead of a panic — then verify it with dual-polarity tests. This wave creates `proptest::strict` and nothing downstream of it.

## Strict API contract

This is the contract for the module this wave builds. It is reproduced here so the wave is self-contained; do not rely on any external plan document.

`proptest::strict` is gated behind `proptest`'s default-on `strict-test` feature and is only available when `std` is also on (it must not exist in `no_std`/`alloc`-only builds). It re-exports the failure vocabulary from the external `strict-test-support` crate and runs the native `proptest` runner against it:

```rust
pub use strict_test_support::TestFailure;       // re-export, do NOT redefine
pub type TestResult = Result<(), TestFailure>;
pub fn strict_default_config() -> crate::test_runner::Config;
pub fn ensure_property<S, F>(strategy: &S, context: &'static str, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
pub fn ensure_property_with_config<S, F>(strategy: &S, context: &'static str, config: Config, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
```

Runner-outcome → `TestFailure` mapping (mirror the reference in `strict-test-support`'s `property.rs`; the two relevant variants are `PropertyFalsified { context: &'static str, report: String }` and `PropertyAborted { context: &'static str, reason: String }`):

```rust
let mut runner = TestRunner::new(config);            // config: failure persistence DISABLED
let outcome = runner.run(strategy, |input| {
    property(input).map_err(|failure| TestCaseError::fail(failure.to_string()))
});
match outcome {
    Ok(()) => Ok(()),
    Err(e @ TestError::Fail(..)) => Err(TestFailure::PropertyFalsified { context, report: e.to_string() }),
    Err(TestError::Abort(reason)) => Err(TestFailure::PropertyAborted { context, reason: reason.to_string() }),
}
```

Strict seed resolution from the `STRICT_TEST_SEED` env var: unset or unparseable → fixed seed `0x5EED`; `"random"` → `RngSeed::Random`; `"<integer>"` → that fixed integer seed. `strict_default_config` starts from `Config::default()` (so ordinary `PROPTEST_*` env behavior is preserved) and then disables failure persistence, so a strict run never writes a `proptest-regressions/` file. `ensure_property_with_config` overrides config only when the caller passes one explicitly.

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

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. `runner-worker` and `seed-worker` both own `proptest/src/strict.rs`, so they cannot run together. Launch in phases:

- Phase 1 (concurrent — disjoint files): `strict-proptest-wave2-export-worker` (owns `proptest/src/lib.rs`, `proptest/Cargo.toml`) and `strict-proptest-wave2-runner-worker` (owns `proptest/src/strict.rs`).
- Phase 2 (after Phase 1 lands `strict.rs`): `strict-proptest-wave2-seed-worker` extends the same `proptest/src/strict.rs` with seed resolution and its tests.
- Phase 3 (read-only, last): `strict-proptest-wave2-test-worker` verifies the integrated runner and the feature matrix.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave2-runner-worker` — core `proptest::strict` runner API + failure mapping in `proptest/src/strict.rs`.
- `strict-proptest-wave2-seed-worker` — deterministic seed resolution and no-persistence tests, extending `proptest/src/strict.rs`.
- `strict-proptest-wave2-export-worker` — feature gate + module export in `proptest/Cargo.toml` and `proptest/src/lib.rs`.
- `strict-proptest-wave2-test-worker` — integrated verification and `std` / `no_std` boundary checks (read-only).

## Required Work

- Implement `proptest/src/strict.rs` to the Strict API contract above, and export it from `proptest/src/lib.rs` under `#[cfg(feature = "strict-test")]`.
- Preserve ordinary `PROPTEST_*` config behavior through `Config::default()` unless explicit config is provided.
- Add dual-polarity tests for passing, falsified, aborted, seeded, invalid-seed, explicit-config, and no-persistence behavior.
- Do not add prelude exports if doing so creates ambiguity with the legacy property macros.

## Verification Gate

- `cargo test -p proptest --features strict-test strict::`
- Boundary checks (must still build): `cargo build -p proptest --no-default-features --features std` and `cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"` (the strict module must be absent, not broken, in the no_std build).

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- Before committing, keep `AGENTS.md` truthful: `proptest` now exposes a `strict` module behind the `strict-test` feature, so add that neutral fact to the workspace-root `AGENTS.md` and `proptest/src/AGENTS.md` per the `strict-proptest-agents-md` skill. Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, or "the migration". Audit: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" AGENTS.md proptest/src/AGENTS.md` must return nothing.
- Suggested subject: `feat(strict): add native strict property runner`.
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

---
name: strict-proptest-wave6
description: Implement Wave 6 of the strict Proptest migration — structural library refactors that make `proptest` itself panic-free enough for the strict lint policy without broad `#[allow]`s. Use when replacing panicking strategy constructors, unchecked indexing/slicing/swap/chunks, ad-hoc `std::io::Error` creation, direct `println!`/`eprintln!` diagnostics, `std::sync` lock arbitrary impls, and complexity hotspots, and making the sixth wave commit. Launched by the orchestrator after Wave 5 lands.
---

# Strict Proptest Wave 6

## Objective

Refactor `proptest`'s own library code so it satisfies the strict lint policy through architecture rather than broad `#[allow]`s. This wave replaces panicking constructors, unchecked access, ad-hoc IO errors, and direct diagnostics with typed, checked, and structured equivalents, and removes strict-forbidden `std::sync` lock arbitrary impls.

## Refactor contract

These are the exact refactor patterns this wave applies, reproduced here so the wave is self-contained; do not rely on any external plan document. Each worker owns one pattern:

- Constructor — replace panicking (`assert!` / `panic!`) invariants in strategy constructors with typed fallible constructors or validated internal newtypes, but only where invalid inputs are externally reachable. Add one valid-construction and one invalid-construction test per changed constructor.
- Access — replace unchecked indexing / slicing / `slice::swap` / `chunks` in compiled code with checked access helpers or validated iterators. Add one in-bounds and one out-of-bounds/error-path test per replacement.
- Error — replace `std::io::Error::new` / `Error::other` creation paths with typed domain errors that map cleanly into the existing runner error vocabulary.
- Output — replace direct stdout/stderr (`println!` / `eprintln!`) diagnostics with structured runner messages or `log`-based diagnostics where the output is runtime behavior.
- Sync — remove arbitrary impls for `std::sync::{Mutex, RwLock, Condvar}` when they cannot be represented without banned panicking internals; keep channel and non-lock `std::sync` impls only where they can be constructed safely. Prefer API-level proof that the removed strict-forbidden path is unavailable; use compile-fail fixtures only when full compiler integration is the behavior under test.
- Complexity — flatten excessive nesting and split complex types only when the extracted type names a real domain concept.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Treat compile-fail behavior as test-harness behavior, not a source-hygiene exemption. Before adding or preserving a checked-in failing Rust fixture, prove full `rustc` integration is the behavior under test; otherwise move the case to API tests, parser/token/IR tests, quoted macro input, expansion snapshots, or generated temporary-crate diagnostics, and keep incidental fixture syntax idiomatic.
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

Overlaps here are severe. `access-worker` owns the whole `proptest/src` tree and `complexity-worker` owns whole `src` subtrees of all four crates, so each conflicts with every other worker and must run alone. `error-worker` and `output-worker` share `proptest/src/test_runner`, and `constructor-worker`'s `proptest/src/strategy/unions.rs` sits under `error-worker`'s `proptest/src/strategy`. Sequence the overlaps:

- Phase 1 (concurrent — disjoint): `strict-proptest-wave6-constructor-worker` (`strategy/unions.rs`, `collection.rs`, `range_subset.rs`, `bits.rs`, `num/float_samplers.rs`, `sample.rs`) and `strict-proptest-wave6-sync-worker` (`arbitrary/_std/sync.rs`, `tests/fail`).
- Phase 2 (after Phase 1): `strict-proptest-wave6-error-worker` (`test_runner`, `strategy`) — its `strategy` scope overlaps the constructor worker's `strategy/unions.rs`.
- Phase 3 (after Phase 2): `strict-proptest-wave6-output-worker` (`test_runner`, `sugar.rs`) — it shares `test_runner` with the error worker.
- Phase 4 (alone): `strict-proptest-wave6-complexity-worker` — owns whole `src` subtrees of `proptest`, `proptest-macro`, `proptest-derive`, and `proptest-state-machine`.
- Phase 5 (alone, last): `strict-proptest-wave6-access-worker` — the final checked-access sweep over the whole `proptest/src` tree.

The orchestrator may parallelize only provably-disjoint slices; for more parallelism than this phasing allows, give each worker its own git worktree and merge the results.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave6-constructor-worker` — typed fallible constructors / validated newtypes across the strategy constructor modules (`unions.rs`, `collection.rs`, `range_subset.rs`, `bits.rs`, `num/float_samplers.rs`, `sample.rs`).
- `strict-proptest-wave6-sync-worker` — rework strict-forbidden `std::sync` lock arbitrary impls in `arbitrary/_std/sync.rs` plus compile-fail fixtures under `proptest/tests/fail`.
- `strict-proptest-wave6-error-worker` — typed domain errors replacing ad-hoc `std::io::Error` in `proptest/src/test_runner` and `proptest/src/strategy`.
- `strict-proptest-wave6-output-worker` — structured runner diagnostics replacing direct `println!`/`eprintln!` in `proptest/src/test_runner` and `proptest/src/sugar.rs`.
- `strict-proptest-wave6-complexity-worker` — nesting and complex-type cleanup across the `src` trees of all four crates.
- `strict-proptest-wave6-access-worker` — checked indexing/slicing/swap/chunks across the whole `proptest/src` tree.

## Required Work

- Constructor: give every strategy constructor that panics on externally reachable invalid input a typed fallible form, with a valid- and an invalid-construction test each.
- Access: replace compiled-code `[]`, panicking slice methods, `slice::swap`, and unchecked `chunks` with checked helpers or validated iterators, with an in-bounds and an out-of-bounds/error-path test each.
- Error: replace `std::io::Error::new` / `Error::other` paths with typed domain errors that map into the runner error vocabulary, preserving replay, fork, timeout, and failure-persistence behavior.
- Output: replace direct `println!` / `eprintln!` diagnostics with structured runner messages or `log`-based diagnostics where output is runtime behavior, keeping all user-observable information.
- Sync: remove `std::sync::{Mutex, RwLock, Condvar}` arbitrary impls that need banned panicking internals, keep safely-constructible channel/non-lock impls, and add API coverage first; add compile-fail coverage only when the removed path specifically needs compiler-boundary proof.
- Complexity: flatten excessive nesting and split complex types only where the extracted type names a real domain concept.

## Verification Gate

- Run focused tests for every touched module across the affected crates.
- Run `cargo +nightly clippy` on the affected crate(s) near closure (for example `cargo +nightly clippy -p proptest --all-targets`) without adding broad `#[allow]`s to silence the strict lints.
- When the matching paths change, run the boundary builds: `cargo build -p proptest --no-default-features --features std`, `cargo build -p proptest --no-default-features --features fork`, and `cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"`.

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- Before committing, keep `AGENTS.md` truthful: if this wave removed the `std::sync::{Mutex, RwLock, Condvar}` arbitrary impls, record that in `proptest/src/arbitrary/_std/AGENTS.md`; record new typed strategy constructors in `proptest/src/strategy/AGENTS.md`; record typed runner errors and structured diagnostics in `proptest/src/test_runner/AGENTS.md`; and update the workspace-root `AGENTS.md` only if a public impl or feature set changed. Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, or "the migration". Follow the `strict-proptest-agents-md` skill. Audit: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" AGENTS.md proptest/src/arbitrary/_std/AGENTS.md proptest/src/strategy/AGENTS.md proptest/src/test_runner/AGENTS.md` must return nothing.
- Suggested subject: `refactor(proptest)!: remove panicking paths for strict policy`.
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

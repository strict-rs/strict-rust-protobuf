---
name: strict-proptest-orchestrator
description: Orchestrate the strict Proptest structural refactor from the repo root. Use when coordinating the seven-wave implementation, launching full-context subagents per wave, enforcing wave gates, committing once per wave with `git add .` only at wave boundaries, and preventing any edit to the strict-test-support-rs wrapper. This is the entry point for the whole migration; start here before any wave.
---

# Strict Proptest Orchestrator

Run the strict Proptest migration from `/home/openai/strict-rs/strict-proptest` without drifting from the seven-wave plan. You are the conductor: you sequence waves, launch each wave's workers, integrate and verify their output, keep `AGENTS.md` truthful, and make exactly one commit per wave.

This skill set is shared across harnesses: the canonical copy lives in `.agents/skills/` (Codex-native) and Claude Code reads it through the `.claude/skills` symlink. The same `SKILL.md` drives both; only the launch mechanism differs (see the launch protocol below).

## Objective

Drive all seven waves to green, in order, one commit each, with every hard rule held and every wave gate actually run — never paraphrased or skipped.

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
- Workers never stage or commit. Only you commit, once, at the wave boundary.

## File ownership & concurrency

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. Each wave skill lists its **safe concurrency groups**: launch a group's disjoint-scope workers together, let them land, then launch the next group. Workers that share a file run in different groups (sequentially) or in separate worktrees you merge. Read-only verification workers run last.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Keep AGENTS.md truthful at wave commits

`AGENTS.md` files are committed and state the *current facts* of the codebase. When a wave lands a user-observable change — a new module or public API, a changed build/test/feature command, a removed impl — its commit must also update the affected `AGENTS.md` (workspace root plus the nearest directory-scoped one) per the `strict-proptest-agents-md` skill. An `AGENTS.md` must never name a skill, the skills directory, `.agents`/`.claude`/`.codex`, `REFACTOR.md`, "the strict migration", waves, or workers — it describes landed code only. Confirm each wave performed this before accepting its commit.

## Required Sequence

1. Confirm the worktree starts from the intended base and that no unrelated user work will be overwritten.
2. Run exactly one wave at a time in this order: Wave 1 foundation, Wave 2 strict runner, Wave 3 attribute macro, Wave 4 state machine, Wave 5 test vocabulary, Wave 6 library refactors, Wave 7 lint/docs closure.
3. For each wave, open the matching wave skill and launch only that wave's worker skills, group by group, following that wave's safe concurrency groups.
4. Integrate worker results, resolve conflicts, run the wave gate, update any AGENTS.md the wave made stale, then commit that completed wave with `git add .`.
5. Do not start implementation for the next wave before the current wave commit exists.
6. After Wave 7, use `strict-proptest-completion` for final audit and handoff.

## Wave Skills

- Wave 1: `strict-proptest-wave1`.
- Wave 2: `strict-proptest-wave2`.
- Wave 3: `strict-proptest-wave3`.
- Wave 4: `strict-proptest-wave4`.
- Wave 5: `strict-proptest-wave5`.
- Wave 6: `strict-proptest-wave6`.
- Wave 7: `strict-proptest-wave7`.
- Completion audit: `strict-proptest-completion`.
- AGENTS.md updates (any wave): `strict-proptest-agents-md`.

## Final Verification Matrix

Run these commands at the appropriate gates and all together before the final wave commit:

```sh
cargo +nightly fmt --all
cargo metadata --no-deps --format-version 1
cargo +nightly clippy --workspace --all-targets --all-features
cargo test -p proptest
cargo test -p proptest --test attr_macro --features attr-macro
cargo test -p proptest-macro
cargo +nightly test -p proptest-derive
cargo +nightly test -p proptest-derive --features boxed_union
cargo test -p proptest-state-machine
cargo build -p proptest --no-default-features --features std
cargo build -p proptest --no-default-features --features fork
cargo +nightly build -p proptest --no-default-features --features "no_std alloc unstable hardware-rng"
cd proptest/test-persistence-location && ./run-tests.sh
```

Run these audits before the final wave commit:

```sh
rg -n "assert!|assert_eq!|assert_ne!|panic!|unwrap\(|expect\(|println!|eprintln!" -g '*.rs'
rg -n "proptest!|prop_assert|prop_assume" -g '*.rs'
rg -n "std::sync::(Mutex|RwLock|Condvar)|std::io::Error::(new|other)" -g '*.rs'
```

## Stop Conditions

- Stop if satisfying a wave would require editing `strict-test-support-rs`.
- Stop if a no_std build would require changing `strict-test-support-rs` instead of gating strict APIs in `proptest`.
- Stop if a public API cannot become panic-free without a breaking signature change that is not already part of the active wave.
- Stop if a worker changed files outside its owned scope and the integration path is unclear.

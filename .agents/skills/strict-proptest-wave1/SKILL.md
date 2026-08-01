---
name: strict-proptest-wave1
description: Implement Wave 1 of the strict Proptest migration — the dependency and lint contract foundation. Use when wiring the external `strict-test-support` dependency, adding `proptest`'s default-on `strict-test` feature, pointing `clippy.toml` helper comments at `proptest::strict::ensure_property`, verifying workspace metadata, and making the first wave commit. This is the foundation wave the orchestrator runs first; it wires plumbing only and does not implement the runner.
---

# Strict Proptest Wave 1

## Objective

Establish the dependency and lint foundation the rest of the strict migration builds on: wire the external `strict-test-support` dependency, add `proptest`'s default-on `strict-test` feature, and point the lint helper comments at the native strict API. This wave wires plumbing only — it does **not** implement the `proptest::strict` runner (that is the next wave).

## Strict foundation contract

This is the contract for what this wave wires. It is reproduced here so the wave is self-contained; do not rely on any external plan document. None of it is pre-staged — there is no `strict-test` feature, no `clippy.toml`, no `strict-test-support` dependency, and no `[workspace.lints]` anywhere yet, so each piece is created from scratch.

- Dependency: `strict-test-support` is added to the workspace `[workspace.dependencies]` table as an external **git** dependency — the source is the `earthlings-dev/strict-test-support-rs` repository (a local read-only checkout exists at `/home/openai/strict-rs/strict-test-support-rs`; pick the git URL form your environment uses, do not depend on it by `path`) — and pinned by `Cargo.lock`; `proptest` inherits it as an **optional** dependency (`{ workspace = true, optional = true }`).
- Feature: `proptest` gains a default-on `strict-test` feature that pulls in `std` and the optional `strict-test-support` dependency:

  ```toml
  [features]
  default = ["std", "fork", "timeout", "bit-set", "strict-test"]
  strict-test = ["std", "dep:strict-test-support"]
  ```

  The strict surface is therefore reachable only when both `strict-test` and `std` are enabled; no-default, `no_std`, and `alloc`-only builds never gain `strict-test-support`, preserving current behavior.
- Lint comments: `clippy.toml` (created if absent) carries helper comments that name `proptest::strict::ensure_property` as the intended destination API — **not** `strict_test_support::ensure_property`. The native module does not exist yet; the comment points at where it will live.
- Lint opt-in: `lints.workspace = true` is added only where a crate's current baseline already supports the first strict API work without broad suppressions. Premature opt-in is a defect this wave avoids.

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

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. This wave's two writer workers own disjoint files — the manifest worker owns the manifests and lockfile, the lint worker owns `clippy.toml` — so they run together; the read-only metadata worker runs last. Launch in phases:

- Phase 1 (concurrent — disjoint files): `strict-proptest-wave1-manifest-worker` (owns `Cargo.toml`, `proptest/Cargo.toml`, `Cargo.lock`) and `strict-proptest-wave1-lint-worker` (owns `clippy.toml`).
- Phase 2 (read-only, last): `strict-proptest-wave1-metadata-worker` verifies that workspace metadata resolves after the writers land.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave1-manifest-worker` — workspace `strict-test-support` dependency + `proptest` `strict-test` feature wiring in `Cargo.toml`, `proptest/Cargo.toml`, `Cargo.lock`.
- `strict-proptest-wave1-lint-worker` — align `clippy.toml` helper comments to name `proptest::strict::ensure_property` (creating `clippy.toml` if absent).
- `strict-proptest-wave1-metadata-worker` — verify workspace metadata resolves and report readiness evidence (read-only).

## Required Work

- Wire `strict-test-support` into `[workspace.dependencies]` as a git dependency, take it as an optional dependency in `proptest`, and pin it in `Cargo.lock`.
- Add `proptest`'s default-on `strict-test` feature so it enables `std` and the optional `strict-test-support` dependency, keeping strict APIs unavailable unless both `strict-test` and `std` are on.
- Create `clippy.toml` and point its property-helper comments at `proptest::strict::ensure_property`, not `strict_test_support::ensure_property`.
- Add `lints.workspace = true` only where a crate's current baseline supports the first strict API work without broad suppressions; do not implement `proptest::strict` in this wave.

## Verification Gate

- `cargo metadata --no-deps --format-version 1`

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- Before committing, keep `AGENTS.md` truthful. This wave adds `strict-test` to `proptest`'s **default** features, which makes one existing fact stale: the workspace-root `AGENTS.md` enumerates `The default feature set is ["std", "fork", "timeout", "bit-set"]` — update that line to include `"strict-test"`. Do **not** yet document the `strict` module or its behavior (those land in the next wave). Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, "the migration", waves, or workers. Audit any file you touch: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" AGENTS.md` must return nothing.
- Suggested subject: `build(workspace): introduce strict lint foundation`.
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

---
name: strict-proptest-wave3
description: Implement Wave 3 of the strict Proptest migration — strict `#[property_test]` code generation. Use when making proptest-macro emit tests that return `proptest::strict::TestResult` and run through `proptest::strict::ensure_property`, rejecting `()` property bodies and invalid `proptest_path` at compile time, regenerating macro snapshots and compile-pass/fail fixtures, and making the third wave commit. Launched by the orchestrator after Wave 2 lands.
---

# Strict Proptest Wave 3

## Objective

Make the `#[property_test]` attribute macro generate tests that run through the native strict runner instead of a hand-rolled `TestRunner` that panics on failure: the generated wrapper returns `proptest::strict::TestResult` and calls `proptest::strict::ensure_property`, and a `()` property body or an invalid `proptest_path` is rejected at compile time. This wave rewrites proptest-macro's codegen plus the validation, snapshot, and integration coverage around it; it consumes the `proptest::strict` module Wave 2 built and changes nothing upstream of it.

## Generated strict test contract

This is the contract for the code `#[property_test]` emits after this wave. It is reproduced here so the wave is self-contained; do not rely on any external plan document.

`#[property_test]` rewrites the annotated `fn` into a strict test wrapper. Instead of manually constructing a `TestRunner` and panicking on `TestError`, the generated wrapper returns `proptest::strict::TestResult` and drives the property through `proptest::strict::ensure_property`:

```rust
#[test]
fn <name>() -> #proptest_path::strict::TestResult {
    // ... synthesized params struct + its Arbitrary impl ...
    #proptest_path::strict::ensure_property(&strategy, "<context>", |params| { <body> })
}
```

- `#proptest_path` is the macro's resolved crate path — `::proptest` by default, or the value of the `proptest_path = ...` attribute option when the caller overrides it. The strict module is always reached through that path (`#proptest_path::strict::...`), never hard-coded.
- `<context>` is a stable `&'static str` label for the property (e.g. the test name).
- `<body>` is the original fn body; the property closure receives the generated params and must evaluate to `proptest::strict::TestResult`.

The wrapper consumes the Wave 2 surface (behind `proptest`'s default-on `strict-test` feature, `std` only):

```rust
pub type TestResult = Result<(), TestFailure>;   // TestFailure re-exported from strict-test-support
pub fn ensure_property<S, F>(strategy: &S, context: &'static str, property: F) -> TestResult
    where S: Strategy, F: Fn(S::Value) -> TestResult;
```

Compile-time rejections this wave adds:

- A `()` (unit) property body is a compile error whose message explains that strict property tests must return `Result<(), TestFailure>` / `proptest::strict::TestResult`, not `()`.
- An invalid `proptest_path = ...` option is a compile error.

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

Two forks must never edit the same file concurrently — parallel writes silently clobber one another, and the soft "read and adapt" rule cannot recover lost edits. The snapshot and integration workers reflect and exercise the code the codegen worker generates, so they cannot start until it lands. Launch in phases:

- Phase 1 (concurrent — disjoint source files): `strict-proptest-wave3-codegen-worker` (owns `proptest-macro/src/property_test/codegen/mod.rs`, `proptest-macro/src/property_test/codegen/test_body.rs`, `proptest-macro/src/property_test/options.rs`) and `strict-proptest-wave3-validation-worker` (owns `proptest-macro/src/property_test/validate.rs`, `proptest-macro/src/property_test/utils.rs`, `proptest/tests/fail`).
- Phase 2 (after Phase 1's codegen lands the new generated output; concurrent — disjoint files): `strict-proptest-wave3-snapshot-worker` regenerates the `proptest-macro` snapshots and codegen fixtures, and `strict-proptest-wave3-integration-worker` adds compile-pass coverage under `proptest/tests/pass`.

## Wave Commit Rules

- Make exactly one commit per completed wave.
- Use `git add .` only at the wave boundary, after integration and verification.
- Never create arbitrary slice commits.
- Use the repository commit format: `type(scope): structural imperative description`, with a required scope and no `chore` type.
- Pass the commit message with a heredoc so section spacing survives.

## Worker Skills

- `strict-proptest-wave3-codegen-worker` — migrate the generated code to the native strict runner in `proptest-macro/src/property_test/codegen/` and `options.rs`.
- `strict-proptest-wave3-validation-worker` — strict return validation and compile-fail coverage in `validate.rs`/`utils.rs` and `proptest/tests/fail`.
- `strict-proptest-wave3-snapshot-worker` — regenerate the `proptest-macro` snapshots and codegen fixtures for the new strict output.
- `strict-proptest-wave3-integration-worker` — compile-pass coverage for the generated strict tests under `proptest/tests/pass`.

## Required Work

- Rewrite `#[property_test]` codegen so the generated wrapper returns `#proptest_path::strict::TestResult` and drives the property through `#proptest_path::strict::ensure_property(&strategy, "<context>", |params| { <body> })`, reaching the strict module through the resolved `proptest_path` (default `::proptest`).
- Remove the hand-rolled `TestRunner` construction and the panic-on-`TestError` path from the generated code; do not preserve a compatibility mode that panics on runner failure.
- Reject a `()` property body at compile time with a message pointing at `Result<(), TestFailure>` / `proptest::strict::TestResult`, and reject an invalid `proptest_path` at compile time.
- Regenerate the `proptest-macro` snapshots and codegen fixtures, and add compile-pass/compile-fail coverage for custom strategies, default `Arbitrary`, explicit `config`, result-returning bodies, and custom `proptest_path`; use compile-fail fixtures only for the proc-macro diagnostics that require the full compiler boundary.
- Keep the public legacy macros (`proptest!`, `prop_assert*`) intact; this wave changes only the `#[property_test]` generated path.

## Verification Gate

- `cargo test -p proptest-macro`
- `cargo test -p proptest --test attr_macro --features attr-macro`

## Commit Boundary

- Commit only after the wave is integrated and the verification gate has run.
- Use `git add .` at this wave boundary.
- Before committing, keep `AGENTS.md` truthful: `#[property_test]` now generates strict-runner code that returns `proptest::strict::TestResult` and rejects `()` property bodies at compile time, so record that landed fact in `proptest-macro/AGENTS.md` and `proptest-macro/src/property_test/AGENTS.md` per the `strict-proptest-agents-md` skill. Describe landed code only — never name a skill, `REFACTOR.md`, `.agents`/`.claude`/`.codex`, or "the migration". Audit: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" proptest-macro/AGENTS.md proptest-macro/src/property_test/AGENTS.md` must return nothing.
- Suggested subject: `feat(macro)!: generate strict property tests` (breaking — the generated test signature changes).
- Do not create any other commit for this wave.

## Handoff Requirements

- Summarize every worker used and its status.
- List files changed by this wave.
- List exact verification commands and outcomes.
- State whether any stop condition was hit.

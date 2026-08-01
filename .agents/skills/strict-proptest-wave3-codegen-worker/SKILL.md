---
name: strict-proptest-wave3-codegen-worker
description: Migrate `#[property_test]` generated code to the native strict runner — emit wrappers returning `proptest::strict::TestResult` that call `ensure_property` — in `proptest-macro/src/property_test/codegen/` and `options.rs`. Launched by the `strict-proptest-wave3` orchestrator as a Phase-1 worker (concurrent with the validation worker, before the Phase-2 snapshot and integration workers); not a direct entry point.
---

# Wave 3 Codegen Worker

## Objective

Rewrite the `#[property_test]` code generator so the test it emits returns `proptest::strict::TestResult` and runs through `proptest::strict::ensure_property`, dropping the hand-rolled `TestRunner`/panic path.

## Generated code contract

Emit exactly this shape. It is reproduced here so the slice is self-contained; do not depend on any external plan document.

```rust
#[test]
fn <name>() -> #proptest_path::strict::TestResult {
    // ... synthesized params struct + its Arbitrary impl ...
    #proptest_path::strict::ensure_property(&strategy, "<context>", |params| { <body> })
}
```

- `#proptest_path` is the resolved crate path: `::proptest` by default, or the `proptest_path = ...` option value when overridden. Always reach the strict module through that path (`#proptest_path::strict::...`) — never hard-code `::proptest`.
- `<context>` is a stable `&'static str` label for the property (e.g. the test name), passed as `ensure_property`'s second argument.
- `<body>` is the original fn body; the property closure receives the generated params and evaluates to `proptest::strict::TestResult`.
- The Wave 2 surface you call: `pub fn ensure_property<S, F>(strategy: &S, context: &'static str, property: F) -> TestResult where S: Strategy, F: Fn(S::Value) -> TestResult;` with `pub type TestResult = Result<(), TestFailure>;`.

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

- `proptest-macro/src/property_test/codegen/mod.rs`
- `proptest-macro/src/property_test/codegen/test_body.rs`
- `proptest-macro/src/property_test/options.rs`

## Coordination

You run concurrently with the validation worker on disjoint files (it owns `validate.rs`, `utils.rs`, and `proptest/tests/fail`). The Phase-2 snapshot and integration workers mirror and exercise the code you generate, so they start only after you land — leave the generated path complete and building, with the `proptest_path` option resolvable through `options.rs`.

## Required Work

- Generate the wrapper to the Generated code contract: return `#proptest_path::strict::TestResult` and call `#proptest_path::strict::ensure_property(&strategy, "<context>", |params| { <body> })`.
- Remove the manual `TestRunner` construction and the panic-on-`TestError` branch from the generated code; do not preserve a compatibility mode that panics on runner failure.
- Resolve the strict module through the `proptest_path` option (default `::proptest`) so a custom path keeps working end to end.
- Do not change public legacy macros in `proptest/src/sugar.rs`.

## Verification

- `cargo test -p proptest-macro`

## Stop Conditions

- Stop if the correct implementation requires files outside the owned write scope.
- Stop if satisfying the assignment would require editing `strict-test-support-rs` or removing its wrapper/facade.
- Stop if preserving `no_std` would require changing `strict-test-support-rs`.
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

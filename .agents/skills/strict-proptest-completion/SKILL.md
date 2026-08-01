---
name: strict-proptest-completion
description: Audit the completed strict Proptest refactor after all seven wave commits exist. Use when checking final verification, residual `assert!`/`panic!`/`unwrap`/macro usage, commit count, the untouched `strict-test-support-rs` wrapper boundary, AGENTS.md truthfulness, documentation, and handoff readiness. The final step after Wave 7.
---

# Strict Proptest Completion

Use this skill only after Wave 7 has been implemented and committed. It is shared across harnesses through the same `SKILL.md`; nothing here is harness-specific.

## Objective

Prove the migration is actually done and clean: seven wave commits, every gate green, the external wrapper untouched, no unexplained residual panic/macro usage, and every committed `AGENTS.md` accurate and free of references to anything uncommitted.

## Hard Rules

- Work only in `/home/openai/strict-rs/strict-proptest`.
- Do not edit `/home/openai/strict-rs/strict-test-support-rs`.
- Do not remove, edit, deprecate, or redesign `strict_test_support::ensure_property`, the `strict-test-support` `proptest` feature, or any wrapper/facade code outside this repo.
- Treat the strict lint policy as architecture. Do not add broad `#[allow]`, `#[expect]`, lint downgrades, coverage filler, or compatibility shims to appease diagnostics.
- Treat compile-fail behavior as test-harness behavior, not a source-hygiene exemption. Do not classify a checked-in failing Rust fixture as acceptable merely because it is "input data"; require full `rustc` integration to be the behavior under test, and keep incidental fixture syntax idiomatic.
- Preserve `no_std` and `alloc` behavior by gating strict test APIs in `proptest`; do not require changes in `strict-test-support-rs`.
- Keep public legacy macros available during this initiative unless the current wave explicitly changes a generated strict path. Internal migrated tests should stop using `proptest!`, `prop_assert*`, and `prop_assume!` except for explicit legacy-surface tests.
- Use real behavior tests with positive and negative polarity. Do not add tests that exist only to improve coverage numbers.
- Run `cargo +nightly fmt --all` when implementation edits are made. Do not substitute check-only formatting.

## Completion Audit

- Confirm there are exactly seven initiative commits on top of the starting base for this refactor session.
- Confirm no commit exists for arbitrary mini-slices or unplanned partial wave work.
- Confirm `strict-test-support-rs` was not edited and wrapper removal was not attempted.
- Confirm every wave gate recorded its real commands and outcomes.
- Confirm final docs, changelogs, examples, and generated outputs are synchronized.
- Confirm `proptest/README.md` was not hand-edited directly (it is generated).
- Confirm compile-diagnostic fixtures, if any remain, are justified by a real compiler-boundary behavior rather than by parser, normalization, or expansion intent that belongs in quoted macro input, parser/token/IR tests, snapshots, or generated temporary-crate diagnostics.
- Confirm every committed `AGENTS.md` is truthful and clean (see the AGENTS.md audit below).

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

## AGENTS.md audit

The refactor adds real, committed facts (a `proptest::strict` module, changed feature flags, possibly removed impls), so `AGENTS.md` files should have been updated to match. Confirm, per the `strict-proptest-agents-md` skill:

- The workspace-root and affected directory-scoped `AGENTS.md` reflect the landed strict facts.
- No `AGENTS.md` references anything uncommitted: `rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" $(git ls-files '*AGENTS.md')` returns nothing.
- No `AGENTS.md` reads as a plan (no "we will", TODOs, wave/worker language) or carries PII/session fixtures.

## Residual Classification

Every survivor from the final `rg` audits must be classified as one of these:

- Removed by the implementation.
- Migrated to strict failure vocabulary.
- Explicit legacy-surface compatibility test.
- Documentation example intentionally showing legacy public macro behavior.

Do not accept unexplained survivors.
Do not use "input data", "raw compiler input", or "compile-fail fixture" as an
escape hatch for non-idiomatic checked-in Rust source. If unusual syntax is only
derive/parser input, it belongs upstream in parser/token/IR tests or targeted
expansion snapshots, not in broad runtime or compile-diagnostic fixtures.

## Final Handoff

Report:

- The seven commit subjects.
- The final verification commands and outcomes.
- The residual audit classifications.
- The AGENTS.md audit result.
- Any stop condition encountered and the exact reason.
- Any user validation required before future wrapper removal is reconsidered.

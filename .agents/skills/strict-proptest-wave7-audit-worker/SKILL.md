---
name: strict-proptest-wave7-audit-worker
description: Run the final residual `rg` audits (panicking assertions, `proptest!`/`prop_assert`/`prop_assume`, std locks, ad-hoc IO errors) over the integrated tree and classify every survivor as removed, migrated, explicit legacy-surface, or documentation example. Launched by the `strict-proptest-wave7` orchestrator as the Phase-2 read-only worker (after the lints and docs workers land); not a direct entry point.
---

# Wave 7 Audit Worker

## Objective

Run the closing residual audits over the integrated tree and account for every survivor, so the wave commits with no unexplained panicking assertion, legacy property macro, std lock, or ad-hoc IO error.

## Audit & classification contract

Run exactly these greps and classify every match; this is reproduced here so the slice is self-contained.

```sh
rg -n "assert!|assert_eq!|assert_ne!|panic!|unwrap\(|expect\(|println!|eprintln!" -g '*.rs'
rg -n "proptest!|prop_assert|prop_assume" -g '*.rs'
rg -n "std::sync::(Mutex|RwLock|Condvar)|std::io::Error::(new|other)" -g '*.rs'
```

Every survivor must fall into exactly one of these classes:

- Removed by the implementation (no longer present where the legacy form used to be).
- Migrated to the strict failure vocabulary (`Result<(), TestFailure>`, `ensure*`, `ensure_property`).
- An explicit legacy-surface compatibility test (intentionally exercising the retained public macro).
- A documentation example intentionally showing legacy public macro behavior.

Unexplained survivors are not acceptable.

Also audit compile-diagnostic and runtime fixture shape when the residual list points there. Do not classify a checked-in compile-failing `.rs` file as acceptable merely because it is "input data"; it is acceptable only when full `rustc` integration is the behavior under test and all incidental syntax remains idiomatic.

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

## Worker Rules

- Do not commit, amend, reset, rebase, stash, stage, or run `git add`.
- Do not revert another worker's edits. If a touched file already changed, read it and adapt.
- Stay inside the owned write scope. If the correct fix requires files outside the owned scope, stop and report the exact additional files and reason.
- Keep final output short and structured with: `Status`, `Files changed`, `Behavior`, `Tests run`, `Open issues`, and `Stop condition hit`.

## Owned Write Scope

- Read-only by default. Make no file edits unless the orchestrator explicitly grants a narrow owned path. You report classified survivors; you do not fix — surface any required fix back to the writer workers through the orchestrator.

## Required Work

- Run the three residual audits above after the lints and docs workers have integrated.
- Classify every survivor into exactly one of the four classes, reporting each with its `file:line`.
- Do not mark the wave complete with any unexplained survivor; report the count and class breakdown.

## Verification

- `rg -n "assert!|assert_eq!|assert_ne!|panic!|unwrap\(|expect\(|println!|eprintln!" -g '*.rs'`
- `rg -n "proptest!|prop_assert|prop_assume" -g '*.rs'`
- `rg -n "std::sync::(Mutex|RwLock|Condvar)|std::io::Error::(new|other)" -g '*.rs'`

## Stop Conditions

- Stop if a survivor's correct fix requires editing a file outside your read-only scope (report it to the orchestrator instead of fixing it).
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

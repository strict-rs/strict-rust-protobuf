---
name: strict-proptest-wave1-manifest-worker
description: Wire the workspace `strict-test-support` git dependency and `proptest`'s default-on `strict-test` feature in `Cargo.toml`, `proptest/Cargo.toml`, and `Cargo.lock`. Launched by the `strict-proptest-wave1` orchestrator as a Phase-1 worker (concurrent with the lint worker); not a direct entry point.
---

# Wave 1 Manifest Worker

## Objective

Wire the workspace `strict-test-support` git dependency and `proptest`'s default-on `strict-test` feature across `Cargo.toml`, `proptest/Cargo.toml`, and `Cargo.lock`.

## Manifest contract

Produce exactly this wiring; it is reproduced here so the slice is self-contained. None of it exists yet — create it.

- Workspace `Cargo.toml`: add `strict-test-support` to `[workspace.dependencies]` as an external **git** dependency (`git = <strict-test-support repository>`), so `proptest` can inherit it. It is pinned by `Cargo.lock`.
- `proptest/Cargo.toml`: take the dependency as **optional** and add a default-on `strict-test` feature:

  ```toml
  [dependencies]
  strict-test-support = { workspace = true, optional = true }

  [features]
  default = ["std", "fork", "timeout", "bit-set", "strict-test"]
  strict-test = ["std", "dep:strict-test-support"]
  ```

- The `strict-test` feature must enable `std` and the optional `strict-test-support` dependency. Strict APIs stay unreachable unless both `strict-test` and `std` are on, so no-default, `no_std`, and `alloc`-only builds never pull in `strict-test-support`.
- `lints.workspace = true` opt-in: add it (and any `[workspace.lints]` table) only where a crate's current baseline already supports the first strict API work without broad suppressions. If no crate qualifies yet, add none.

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

- `Cargo.toml`
- `proptest/Cargo.toml`
- `Cargo.lock`

## Required Work

- Add `strict-test-support` to `[workspace.dependencies]` as a git dependency and reference it from `proptest/Cargo.toml` with `{ workspace = true, optional = true }`.
- Add `proptest`'s default-on `strict-test` feature so it enables `std` and the optional `strict-test-support` dependency.
- Pin the dependency in `Cargo.lock` and keep the no-default and `no_std`/`alloc` feature combinations free of `strict-test-support`.
- Opt a crate into `lints.workspace = true` only where its current baseline supports the first strict API work without broad suppressions; otherwise leave the opt-in out.

## Verification

- `cargo metadata --no-deps --format-version 1`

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

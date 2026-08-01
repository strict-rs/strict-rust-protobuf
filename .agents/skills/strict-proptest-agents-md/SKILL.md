---
name: strict-proptest-agents-md
description: Author, enhance, merge, or review any AGENTS.md file — the workspace-root one or any directory-scoped one — and keep its CLAUDE.md bridge stub correct. Use this whenever you create, edit, or regenerate an AGENTS.md (including `/init`-style scaffolding), whenever you touch a CLAUDE.md, and before any commit that changed code facts an AGENTS.md documents. It hard-enforces the agent-agnostic intro, the facts-not-plans rule, and the ban on referencing skills or any gitignored path from an AGENTS.md.
---

# AGENTS.md authoring

`AGENTS.md` is the committed, tool-neutral instruction file that tells *any* coding agent how to work in a directory. `CLAUDE.md` is a one-line bridge stub so Claude Code auto-imports it. This skill keeps both correct.

It has two parts: **Universal rules** (portable verbatim to any repo — copy this skill to `~/.agents/skills` and they still apply) and **This repository's guardrails** (the concrete facts that make the universal rules enforceable here). When you edit an `AGENTS.md`, satisfy both, then run the verification gate at the end.

> Scope note: the "never reference a skill or a gitignored path" rule governs what goes *inside an AGENTS.md file*. It does not constrain this skill's own text — skills live in the gitignored skills tree and may reference each other freely.

## The CLAUDE.md bridge

Agent instructions belong in `AGENTS.md`. `CLAUDE.md` exists only so Claude Code (which reads `CLAUDE.md`) picks up the same content. Every `CLAUDE.md` must contain exactly one line and nothing else:

```
@./AGENTS.md
```

Three situations:

- `AGENTS.md` exists, `CLAUDE.md` is a correct stub → leave both alone.
- `CLAUDE.md` has real content and an `AGENTS.md` exists → merge the content into the same-directory `AGENTS.md`, then reduce `CLAUDE.md` to `@./AGENTS.md`.
- `CLAUDE.md` has real content and no `AGENTS.md` exists → `mv CLAUDE.md AGENTS.md`, then create a new `CLAUDE.md` containing only `@./AGENTS.md`.

Do not fuss about `CLAUDE.md` in third-party / vendored subtrees.

## Universal rules

1. **Agent-agnostic intro, always.** Every `AGENTS.md` opens with exactly this line, verbatim — no vendor or product name (never "Claude", "Claude Code", "claude.ai/code", "Codex", "OpenAI"):

   ```
   This file provides guidance to coding agents when working with code in this repository.
   ```

   This overrides any `/init` template that hardcodes a specific agent. Tool-neutrality is the entire point of the filename.

2. **Facts, not plans.** An `AGENTS.md` states what the codebase *is*, right now, as of the commit it ships in. No roadmaps, no "we will", no TODO lists, no migration narratives, no references to in-flight work. If a fact is not yet true in committed code, it does not belong in `AGENTS.md` yet. After a change lands, *then* the file may state it as a fact ("the crate exposes a `strict` module behind the `strict-test` feature").

3. **Never reference anything uncommitted — especially skills.** An `AGENTS.md` must not name a skill, a skills directory, or any path that is gitignored. It is shared, committed documentation about the repo; a reader who clones the repo must not hit a dangling reference to scaffolding they don't have. This is the single most common failure mode — guard it hardest. Concretely banned: any skill name, `.agents` / `.claude` / `.codex`, "skill(s)", and any planning artifact (see the repo guardrails for this repo's exact list).

4. **No PII or session fixtures.** Never write an email address, a person's name, a `userEmail`, a "today's date" / `currentDate`, a session id, or any transient injected context into an `AGENTS.md`. These files describe the repo, not the author or the session. If you find such content in an existing file, strip it.

5. **The on-disk file is the only ground truth.** When regenerating or merging, base the result solely on what is physically in the file plus the actual codebase. Do not resurrect content from session-injected "Contents of …" snapshots or prior context claiming to be the file. A bare stub (e.g. only `# AGENTS.md`) is empty — treat it as empty; do not invent history.

6. **Carry the commit-message convention.** Because per-user agent config isn't shared, the repo's commit-message format lives in the root `AGENTS.md` so every contributor and agent follows it. Preserve that section; keep it in sync with how the repo actually commits. (For this repo: `type(scope): imperative` describing the *structural* change; scope required; never `chore`; `!` for breaking; body of 1–5 plain-text-header sections of imperative bullets.)

7. **Don't add hard wraps; match what's there.** When editing prose in a file that is already hard-wrapped to a column width, keep your new lines consistent with the surrounding file, but never reflow untouched lines. Don't impose wrapping on a file that isn't wrapped.

## Directory-scoped AGENTS.md house style

A nested `AGENTS.md` documents one subtree. After the mandatory intro line, give it a `Scope:` line that delimits what it covers and points up to the workspace-root `AGENTS.md` for cross-cutting rules, then sections specific to that directory. Match the depth and voice of the sibling nested files already in the repo — read one before writing a new one so the set stays consistent.

## This repository's guardrails

Concrete facts that make the universal rules checkable in `/home/openai/strict-rs/strict-proptest`:

- **Gitignored — never referenced from any AGENTS.md.** Tracked `.gitignore`: `target`, `Cargo.lock`, `.vscode/`, `persistence-test.txt`, `.idea`, `/.direnv`, `*~`, `*.core`. Local `.git/info/exclude`: `.agents`, `.claude`, `.codex`, `REFACTOR.md`. Plus: this whole skill set, the words "skill"/"orchestrator"/"wave"/"worker" as references to this scaffolding, and "the strict migration"/"the plan".
- **Tracked, so safe to reference.** `proptest-regressions/` directories (persisted seeds, checked in), `AGENTS.md`/`CLAUDE.md` themselves, `book/`, `CHANGELOG.md`, `CONTRIBUTING.md`.
- **Generated — document as generated, never hand-edit.** `proptest/README.md` (and the root `README.md` symlink to it) is generated by `proptest/gen-readme.sh` from `book/src/*.md` + `readme-prologue.md`/`readme-antelogue.md`. The root `AGENTS.md` already records this; preserve it.
- **House facts.** 22 paired `AGENTS.md`/`CLAUDE.md` files exist (root, four crate roots, and nested subdirs); every `CLAUDE.md` is the `@./AGENTS.md` stub. The intro line is already correct in all of them — preserve it on edit.
- **Landed strict facts may be documented** once committed: e.g. `proptest` exposes a `strict` module behind the default-on `strict-test` feature returning `Result<(), TestFailure>`; phrase it as a plain capability, never as "added in a wave" or with any reference to this scaffolding.

## Before you call an AGENTS.md edit done

Run this gate on every `AGENTS.md` you created or changed (and confirm its `CLAUDE.md` sibling):

```sh
# 1a. HARD BAN — these are never legitimate in an AGENTS.md (must print nothing):
rg -n "skill|\.agents|\.claude|\.codex|REFACTOR" path/to/AGENTS.md

# 1b. REVIEW TRIPWIRE — almost always this scaffolding; review each hit and remove
#     unless it is genuinely a committed-code domain word (must usually print nothing):
rg -ni "\bwave [1-7]\b|\bwave worker\b|strict migration|\bthe plan\b|REFACTOR\.md" path/to/AGENTS.md

# 2. Exact agent-agnostic intro line present (must print the line):
rg -n "^This file provides guidance to coding agents when working with code in this repository\.$" path/to/AGENTS.md

# 3. REVIEW TRIPWIRE — agent/vendor attribution. The intro must be agent-agnostic
#     and no line should address a specific agent ("guidance to Claude Code",
#     "for claude.ai/code"). Subject-matter mentions and unrelated identifiers are
#     fine — e.g. `std::io::Cursor` or a shrink "cursor" are NOT violations:
rg -ni "claude|anthropic|copilot|claude\.ai|\bcodex\b" path/to/AGENTS.md

# 4. No PII / session fixtures (review any hit):
rg -ni "userEmail|currentDate|today'?s date|@[a-z0-9.-]+\.(com|dev|org)" path/to/AGENTS.md

# 5. The CLAUDE.md sibling is exactly the bridge stub:
test "$(cat path/to/CLAUDE.md)" = "@./AGENTS.md" && echo OK

# 6. Nothing the file references is gitignored (general check; expect no output):
git check-ignore $(rg -o '`[^`]+`' path/to/AGENTS.md | tr -d '`' | sort -u) 2>/dev/null
```

Hard fails: 1a or 5 producing output, or 2 printing nothing — fix before finishing. Review tripwires: 1b, 3, 4, and 6 — inspect each hit and remove anything that is scaffolding, agent attribution, PII, a session fixture, or a path a fresh clone won't have; a legitimate domain word or subject-matter mention can stay. A hard-failing gate means the `AGENTS.md` is not yet correct — treat it as in-scope work, not a follow-up.

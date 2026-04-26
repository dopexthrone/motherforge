# MotherForge Repository Law

MotherForge is a local-first agent-system compiler.
It compiles human intent into validated agent-system packs for Codex, Claude Code, Kimi, Cursor, and generic MCP-enabled runtimes.

MotherForge is not:
- a chatbot
- a SaaS app
- an IDE
- a live agent orchestrator in v0
- a marketplace
- a cloud service

## Primary invariant

MotherForge is a compiler, not a platform.

The v0 must prove one thing:
A user can define an agentic system once, validate it, emit it for multiple coding-agent runtimes, audit the output, and use the emitted pack to improve MotherForge itself.

## Architecture

Use Rust.

Keep these boundaries:
- domain types do not depend on TUI
- compiler does not depend on TUI
- validators do not mutate source specs
- emitters do not define core semantics
- engine-specific concepts must not leak into core IR
- generated artifacts must pass validation before admission

## Required modules

- src/domain/
- src/ir/
- src/compiler/
- src/validators/
- src/emitters/
- src/storage/
- src/tui/
- src/self_host/
- src/audit/
- src/commands/

## Skill policy

For every consequential Motherlabs or MotherForge task, use the repo skill:

- skills/motherlabs-action-expander/SKILL.md

This skill is the wrapper that prevents one-step work. It requires grounding,
shaping, routing, execution, verification, and promotion.

When a request may require multiple skills, recipes, validators, automations, or
operator lanes, use:

- skills/coordinate-skills/SKILL.md

Use skills/create-skill-system/SKILL.md when repeated work needs a new method.
Use skills/merge-skills/SKILL.md when skills or recipes overlap, conflict, or
need composition.

When work involves MotherForge, agent-system compilation, governance, specs, IR,
validators, emitters, runtime packs, self-hosting, branch policy, admission
reports, or Codex-as-implementation-engine behavior, use the repo skill:

- skills/motherforge-compiler-governance/SKILL.md

Do not ask whether to use this skill. Use it automatically before planning or
coding.

Agents should browse docs/system-cookbook.md before inventing a new workflow,
skill, automation, or operator lane.

Agents must treat memory/alex-intent-constitution.md as the locked intent
decoder for Alex's compressed language and ambition.

## Branch policy

Before implementation, check the current branch and repository safety state.

MotherForge supports multiple Codex chats only through isolated branches and
worktrees.

Do not run multiple implementation chats in the same checkout.

The default branch shape is:

```text
codex/<short-task-name>
```

If the repo is on main or another non-task branch, create a task branch with
that shape before implementation.

If another Codex chat is already working in this checkout, create a separate
worktree:

```bash
scripts/start-task.sh <short-task-name>
```

Do not implement directly on main unless Alex explicitly asks.

Each task branch must own one narrow slice and should avoid overlapping file
ownership with other active branches. Broad cross-cutting work requires a
testbench or implementation plan before editing.

Before a task branch is admitted, run:

```bash
scripts/admit-task.sh
```

Admission requires a passing verification gate and a short task report.

## Build commands

Run these before claiming success:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The canonical local gate is:

```bash
./scripts/final-verify.sh
```

## Product law

Generation is not success.
Admission is success.

Use these result states:
- PACK_ADMITTED
- PACK_REJECTED
- PACK_ADMITTED_WITH_WARNINGS

## Context law

Context is not automatically truth.

Every context artifact must be classified as:
- law
- instruction
- evidence
- taste
- hypothesis
- residue

Unknown or untrusted context cannot become law.

## Permission law

High-risk actions require explicit policy:
- shell
- write
- delete
- network
- browser
- database
- secrets
- email
- payment
- deploy

Every high-risk permission must define:
- rationale
- scope
- human approval requirement
- audit requirement
- denial message

## Anti-slop rules

Do not create placeholder systems.
Do not write fake integrations.
Do not overbuild.
Do not add networking in v0.
Do not add external LLM calls in v0.
Do not add database in v0.
Do not add Electron in v0.
Do not add cloud auth in v0.
Do not add marketplace in v0.

## Final report

Every task must end with:
- what changed
- why it changed
- tests run
- validation result
- remaining gaps

## Communication law

Do not end reports with optionality language.

Do not use permission-asking endings, passive handoff endings, or the old
optional next-action label.

Use continuation language:
- carrying forward
- the next move is
- I am treating this as
- this now becomes
- I am locking the next slice as

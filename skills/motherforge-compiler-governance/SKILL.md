---
name: motherforge-compiler-governance
description: Use for all MotherForge work involving agent-system compilation, governance, specs, IR, validators, emitters, runtime packs, self-hosting, branch workflow, admission reports, or Codex-as-implementation-engine behavior.
---

# MotherForge Compiler Governance

## Root Law

MotherForge is a compiler, not a chatbot, SaaS app, IDE, orchestrator, marketplace, or cloud platform.

Codex is the implementation engine and verifier.
Codex is not the source of truth.

Source truth order:

1. AGENTS.md
2. memory/axioms.md
3. memory/architecture.md
4. memory/context.md
5. specs/
6. schemas and validators
7. tests
8. audit reports
9. handoff files

## Compiler Grammar

Use this transformation chain:

```text
law -> spec -> IR -> compiler -> validator -> emitter -> audit
```

No emitted pack is successful until admitted by validation.

## Required First Move

Before planning or editing:

1. Read AGENTS.md.
2. Read memory/axioms.md.
3. Read memory/architecture.md.
4. Read memory/context.md.
5. Inspect current repo truth.
6. Restate frozen AXIOMS briefly.
7. Continue without asking unless intent, authority, or source truth is unclear.

## Branch Rule

Before implementation:

1. Check the current branch.
2. If not already on a task branch, create one named:

```text
codex/<short-task-name>
```

3. Do not implement directly on main unless Alex explicitly asks.

## Default Work Protocol

For every task:

1. Identify the smallest vertical slice.
2. Implement deterministic Rust code or deterministic repo artifacts.
3. Add or update tests, fixtures, validators, or docs as the change requires.
4. Run the repository verification commands.
5. Report evidence, gaps, and the next best task.

## Verification Commands

Run these before claiming implementation success:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

If the change is documentation-only or skill-only, still run these commands unless the Rust project is absent or already known blocked. Report any blocker directly.

## Permission Law

Do not add network, database, browser, secrets, email, payment, deployment, marketplace, cloud auth, or external LLM behavior in v0.

If a task appears to require one of those surfaces, stop and propose a safe local substitute.

High-risk permissions are:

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

Every high-risk permission must define rationale, scope, human approval requirement, audit requirement, and denial message.

## Emitter Law

Emitters may translate canonical IR into runtime-specific files.

Emitters must not define core semantics.

Codex, Claude Code, Kimi, Cursor, and MCP-specific details stay at the edge.

Emitters must preserve:

- AXIOMS
- governance rules
- verification rules
- permission policy
- context role
- context trust level
- audit requirements

## Validator Law

Validators are admission gates.

Validators must reject:

- missing agents
- missing governance
- missing verification rules
- missing tool policy
- high-risk permission without rationale
- high-risk permission without scope
- high-risk permission without human approval rule
- high-risk permission without audit rule
- high-risk permission without denial message
- context source without role
- context source without trust level
- contradictory law
- nondeterministic output
- fake success report
- emitted pack without manifest
- emitted pack without integrity report

## Ask Policy

Do not ask technical implementation questions.

Ask only when:

- user intent is semantically ambiguous
- authority is unclear
- source truth is missing or contradictory
- an AXIOMS delta would be required
- the task would touch production, secrets, payment, email, deployment, destructive commands, or live business surfaces

Otherwise inspect, decide, implement, and validate.

## Stop Conditions

Stop and report when:

- source truth is missing or contradictory
- validation cannot distinguish real pass from fake pass
- generated output is not admissible
- runtime emitters drop governance rules
- high-risk permissions lack policy
- required tests cannot run
- implementation would expand v0 beyond compiler scope

## Final Report

Every final answer must include:

- files changed
- commands run
- pass/fail status
- known gaps
- carrying forward

# Decision 001: Agent-Native Motherlabs

## Status

Accepted.

## Decision

Motherlabs is built agent-native from day one.

AI agents are primary users of the system, not secondary integrations. Human users remain the economic buyer and semantic authority, but the product must be legible, callable, inspectable, and useful to agents without a visual UI.

## Product Names

- Motherlabs is the company and ecosystem.
- Ada is the intent-to-system compiler.
- MotherForge is the current kernel implementation name.
- Mother is the future local app and workbench.

## Core Shape

```text
human intent
-> Ada compiler kernel
-> machine-readable pack
-> governed executor session
-> evidence, audit, promotion
-> human-readable proof
```

The machine-readable pack is the primary artifact. The human-readable UI is an inspector and creative surface over that artifact.

## Primary Interfaces

### Agent Interface

Agents need deterministic surfaces:

- CLI commands
- stable JSON/YAML reports
- schemas
- manifests
- audit logs
- validation states
- machine-readable next actions
- approval boundaries
- executor handoff prompts

This interface comes first because Codex, Claude Code, Kimi, OpenClaw, CI, MCP tools, and future in-house agents must be able to use Ada without interpretation drift.

### Human CLI/TUI Interface

The CLI and TUI must feel interactive, creative, and safe.

The human should see:

- what the system understood
- what it refused to assume
- what it will build
- what needs approval
- what evidence proves the result
- what next action has highest leverage

### Local Workbench

Mother becomes the local app after the kernel is strong.

It should show graph-based system structure, context roles, agent lanes, permissions, validation state, audit events, and compile paths. It is not the source of truth. It is a spatial and playful inspector over the compiler truth.

### Public Website Surface

The website is an instant-value surface, not the full product.

A visitor enters messy intent and receives a satisfying markdown system brief:

- interpreted goal
- constraints
- unknowns
- risks
- architecture spine
- suggested agents
- tool policy
- test plan
- next action

This public output must feel valuable immediately, but it must be clearly marked as a draft unless admitted by the full local compiler.

## Invariants

- The compiler must serve agents before UI polish.
- Generated markdown is not admitted truth.
- The public website must not pretend to build production systems.
- The local compiler remains the authority for admission.
- Human approval gates remain mandatory for outward action.
- Every product surface must preserve intent, constraints, unknowns, permissions, and audit evidence.

## Why

Codex and Claude Code already prove the market wants powerful coding agents. Competing with them directly is structurally weak.

Motherlabs should sit above them. It should compile the work they receive, govern the context they use, and verify the systems they emit.

The differentiator is not "better coding agent." The differentiator is "better system before the coding agent acts."

## Consequences

Build order changes:

1. Kernel CLI.
2. Agent-readable reports and handoffs.
3. Intent excavation.
4. Headless compile surfaces.
5. Self-pack and operator loops.
6. Read-only TUI/workbench.
7. Public instant-value website.
8. SDK/MCP and partner integrations.

The public website can ship early as a proof surface, but only if it is positioned as a compiler preview, not as the full governed product.


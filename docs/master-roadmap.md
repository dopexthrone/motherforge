# Motherlabs Master Roadmap

## North Star

Motherlabs is an intent-to-system semantic compiler. It turns messy human intent into governed build, revenue, and automation systems that executors can run without losing the original meaning.

Motherlabs is built first as Alex's private operating machine. Productization happens only after the private machine proves leverage, revenue, validation, and audit.

## Naming

- Motherlabs is the company and ecosystem.
- Ada is the intent-to-system compiler.
- MotherForge is the current Rust kernel implementation name.
- Mother is the future local app and graph workbench.

## System Stack

```text
Alex intent
-> Ada / MotherForge compiler kernel
-> Context OS truth/runtime spine
-> Ada recursive governance loop
-> OpenClaw operating surface
-> Codex/Claude/Kimi executors
-> evidence, audit, promotion
```

MotherForge owns compilation. Context OS owns truth state. Ada owns recursive governance patterns. OpenClaw owns the always-on operating surface. Executors do work under compiled constraints.

## Product Position

Motherlabs does not compete with Codex or Claude Code as another coding agent.

Motherlabs sits above coding agents. It compiles intent, context, constraints, tools, workflows, tests, and governance into packs those agents can execute.

AI agents are primary users of Ada. Humans are semantic authorities, buyers, validators, and creative directors.

## Roadmap

### Phase 0: Admission

Keep imported implementation packages in `intake/` until they pass verification. Repair build failures, run the verification gates, and promote only verified code into the main repo.

### Phase 1: Kernel

Ship the smallest working CLI chain:

```bash
motherforge init
motherforge new-pack
motherforge compile
motherforge validate
motherforge emit codex
motherforge emit claude
motherforge audit
motherforge self-pack
```

No web UI, database, network calls, external LLM calls, marketplace, or live orchestration in v0.

### Phase 2: Intent Excavation

Add an `ingest/excavate` layer that turns messy intent into goals, constraints, unknowns, risks, entities, workflows, tests, acceptance criteria, and executor handoffs.

### Phase 2.5: Headless Agent Interface

Make every core command agent-readable:

```bash
motherforge compile --report yaml
motherforge validate --report yaml
motherforge emit codex --report yaml
motherforge next-action
```

The exact flags may change, but the contract must not: agents need stable input paths, stable output paths, admission states, approval requirements, evidence, and next actions.

### Phase 3: Self-Pack

Compile Motherlabs itself into a validated pack with agents for build, revenue, proof creation, governance review, failure distillation, and operator reporting.

### Phase 4: Daily Operator Loop

Connect compiler output to the existing `revenue-machine` canon. One daily run produces one evidence-backed next action and clearly marks approval requirements.

### Phase 5: Workbench

Add read-only inspection first: packs, validation status, context roles, agents, tools, permissions, audit, next action, and graph structure. Editing comes later.

Mother is the local workbench. It should feel playful, spatial, and creative, but it must remain an inspector over compiler truth.

### Phase 6: Systems Of Systems

Add pack composition, dependencies, inherited laws, parent/child systems, shared context packs, cross-pack validation, and promotion rules.

### Phase 7: SDK/MCP

Expose stable compile, validate, emit, audit, and pack-ingest surfaces after the kernel is reliable.

### Phase 8: Public Product

Package the proven private machine as the Founder Operating Layer.

The first public website surface is an instant-value compiler preview:

```text
Paste messy intent -> receive a useful markdown system brief.
```

The public brief is a draft. The local compiler is the admission authority.

## Business Model

First offer: Founder Operating Layer.

First revenue loop: Motherlabs sales, not Rocky Mountain Tattoo.

First public proof: Motherlabs compiling itself into a governed build and revenue system.

Outward actions remain approval-gated. Agents may inspect, draft, test, summarize, compile, and propose. They may not publish, send outreach, spend money, deploy risky public changes, change DNS, or modify billing without Alex approval.

## Supporting Decisions

- [Decision 001: Agent-Native Motherlabs](decision-001-agent-native-motherlabs.md)
- [Headless Agent Interface](headless-agent-interface.md)
- [Public Instant-Value Surface](public-instant-value-surface.md)
- [System Cookbook](system-cookbook.md)
- [Automation Candidates](automation-candidates.md)

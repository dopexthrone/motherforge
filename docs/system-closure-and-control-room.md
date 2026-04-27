# Motherlabs System Closure And Control Room Blueprint

Status: current-system closure and next-build plan.

This document rounds up the current Motherlabs / MotherForge / OpenClaw system
and defines the next visual monitoring surface: a node-based graph control room.

The control room is not the source of truth. It is an inspector over compiled
truth, like a reactor station drawing that shows valves, pressure, alarms, and
flow health.

## Boundary Law

Motherlabs is the ecosystem.

MotherForge is one compiler kernel inside that ecosystem.

The internal operating system is the ambient governance, memory, reporting,
skills, automations, and agent coordination layer.

The control-room graph is a separate visual inspector over the ecosystem.

Do not collapse these into one node, title, or authority surface.

```text
Motherlabs ecosystem
  -> internal operating system
  -> MotherForge compiler kernel
  -> Ada / Mother product surface
  -> OpenClaw continuity/control plane
  -> worker agents and runtime packs
  -> public proof/demo/revenue surfaces
  -> control-room graph inspector
```

## Current System Shape

```mermaid
flowchart TB
    Alex["Alex\nsemantic authority\nintent, taste, direction, veto"]
    ML["Motherlabs\necosystem + company + ambition"]
    IOS["Internal operating system\ngovernance, memory, skills, automations"]
    Chat["Codex chatlog\ncompressed intent intake"]
    SAI["Semantic Authority Interface\nsemantic_intent -> meaning -> action_graph"]
    MF["MotherForge\nlocal-first compiler kernel"]
    CR["Control-room graph\nvisual inspector, not source of truth"]
    Ada["Ada / Mother\nfuture compiler product + local workbench"]
    OC["OpenClaw\nambient continuity + control plane"]
    Codex["Codex\nimplementation engine + verifier"]
    Claude["Claude Code\nworker/runtime target"]
    Kimi["Kimi\nhandoff/runtime target"]
    Packs["Runtime packs\nCodex / Claude / Kimi / Cursor / MCP"]
    TB["Testbench\nfixtures, replay, proof gates"]
    MU["MemoryUnit\nworking, episodic, semantic, procedural, entity"]
    Skills["Skills + cookbook\nprocedural memory"]
    Validators["Validators\nadmission gates"]
    Audit["Audit + reports\nevidence ledger"]
    External["External signals\npodcasts, X/Grok, docs, market, users"]
    Public["Public surfaces\nwebsite, proof assets, demos"]

    Alex --> ML
    ML --> IOS
    IOS --> Chat
    Chat --> SAI
    External --> MU
    SAI --> MF
    IOS --> MF
    MU --> MF
    Skills --> MF
    MF --> CR
    IOS --> CR
    MF --> TB
    TB --> Validators
    MF --> Packs
    Packs --> Codex
    Packs --> Claude
    Packs --> Kimi
    Codex --> Audit
    Claude --> Audit
    Kimi --> Audit
    Validators --> Audit
    Audit --> MU
    Audit --> SAI
    MF --> Ada
    OC --> MU
    OC --> Audit
    Public -. "approval-gated" .-> Alex
    CR -. "reports only" .-> Alex
```

## Operating Closure

The current kernel now has these first-class concepts:

- semantic authority interface: vague intent becomes excavated meaning and action graph
- testbench: work cannot pass by self-report alone
- memory units: context is classified before recall, forgetting, or promotion
- authority policy: economic and high-risk authority are explicit policy surfaces
- validators: admission is success, not generation
- emitters: runtime-specific packs stay at the edge
- audit/reports: proof returns to Alex and feeds memory

The current system is not yet a live orchestrator. That is correct for v0.

The next build is a monitoring and planning graph over this system.

The graph must show Motherlabs, MotherForge, the internal operating system, and
the graph UI as separate entities. A graph centered only on MotherForge is a
failed compilation of the intent.

## Control Room Concept

The graph UI should feel like a reactor operating board:

- nodes are systems, packs, skills, validators, automations, reports, tools, agents, and endpoints
- edges are dependencies, authority flows, evidence flows, and execution routes
- lights show state: healthy, warning, blocked, stale, rejected, approval-needed
- gauges show pressure: failures, unresolved intents, stale memory, verification age, automation drift
- valves show gates: approval, validation, audit, permission, promotion
- panels show evidence: latest report, validator findings, linked docs, next build surface

The UI should not invent state. It should read compiled artifacts and reports.

## Node Types

- `intent`: semantic intent, ambiguity, confidence, source
- `meaning`: excavated meaning, assumptions, non-goals, questions
- `action`: action graph node, skill route, validation gate
- `skill`: procedural memory and execution method
- `testbench`: fixtures, replay, proof contract
- `memory`: classified memory unit and forget policy
- `validator`: admission gate and failure class
- `automation`: cadence, authority, last run, next run
- `runtime`: Codex, Claude, Kimi, Cursor, MCP target
- `tool`: local CLI, shell, file, browser, network, payment, deploy policy
- `report`: audit, validation, compilation, emission, check-in
- `external`: source signal, docs, podcast, X/Grok, user feedback

## Health Signals

Minimum signals for v0:

- validation status: admitted, admitted with warnings, rejected
- last verification age
- missing testbench
- missing memory classification
- action node without validation gate
- high-risk authority without approval/audit
- automation failed, stale, or delivery-blocked
- OpenClaw auth/delivery health
- runtime pack emitted but not admitted
- report exists but not promoted

## Functions And Tools Plan

### Graph Export Function

Purpose: export current system state into a static graph artifact.

Inputs:

- specs
- packs
- validation reports
- compile/emission reports
- audit ledger
- automation candidates
- cookbook recipes
- skills

Output:

- `system-graph.json`
- `system-graph.md`

### Health Evaluator

Purpose: compute node colors, alarms, and gauges.

Checks:

- validator findings
- stale reports
- missing evidence
- missing gates
- failed automations
- high-risk authority
- unclassified memory

### Control Room Viewer

Purpose: visual inspector, not source of truth.

First version:

- local static HTML or lightweight web app
- reads `system-graph.json`
- renders graph, status lights, gauges, and selected-node evidence
- no live mutation
- no network requirement

### Build-Surface Recommender

Purpose: identify where to build next.

Inputs:

- blocked nodes
- high-pressure edges
- failed validators
- stale automations
- missing packs

Output:

- ranked next slices
- required proof gate
- promotion target

### Build-Surface Task Compiler

Purpose: emit ranked local task candidates from graph pressure without executing them.

Command:

```bash
motherforge graph tasks
```

Output:

- `.motherforge/control-room/build-surfaces.json`
- ranked red/yellow node tasks
- owner agent
- command hint
- required proof

Rule: graph tasks are recommendations only. They do not mutate specs, runtime
state, public surfaces, OpenClaw config, or production systems.

## Next Build Order

1. Graph export command.
2. Health evaluator.
3. Static control-room viewer.
4. Node evidence panel.
5. Build-surface recommender.
6. Build-surface task compiler.
7. Optional OpenClaw bridge after auth and delivery are healthy.

## Non-Goals

- no live production mutation
- no public deployment by default
- no database in MotherForge v0
- no external LLM calls in MotherForge v0
- no replacing validators with visual status
- no treating graph layout as truth

## Admission Rule

The graph is useful only if it reflects the compiler.

If the graph says healthy but validators fail, the graph is wrong.

If the graph has no evidence link, it is decoration.

If a node cannot explain why it is green, it is not green.

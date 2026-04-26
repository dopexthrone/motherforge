# Motherlabs Automation Spine

The automation spine turns recurring internal work into governed loops.

It does not grant uncontrolled autonomy.

## Model

```text
intent inbox -> context compiler -> action planner -> skill coordinator -> execution route -> verification -> promotion -> triage
```

Ambient build loop:

```text
Alex intent + system-generated intent + chatlog/report residue -> intent compiler -> action planner -> skill coordinator -> verification -> check-in report
```

## Authority Classes

Autonomous loops may:

- inspect local repo state
- read tracked docs, skills, reports, and memory
- read local-only notes for private alignment
- run verification
- draft local reports
- propose validators, skills, recipes, and automation candidates

Approval-gated loops may draft but not execute:

- revenue moves
- public proof assets
- website changes
- outreach
- deployment
- DNS, billing, payment, production, or client-facing work

Forbidden loops may not run:

- secrets access
- billing mutation
- DNS mutation
- publishing
- client messages
- production mutation
- public claims without approval

## Automation Order

1. Daily MotherForge Verifier
2. Daily Internal Compiler Loop
3. Ambient Build Check-In
4. Weekly Skill Excavation
5. Weekly Friction Distiller
6. Weekly Strategy Compiler
7. Proof Asset Compiler
8. Revenue Lane Guard

Revenue Lane Guard remains approval-gated.

## Daily Internal Compiler Loop

Purpose: Produce one ranked internal operating report from current context.

Reads:

- repo state
- intent inbox
- automation reports
- system cookbook
- failure ledger
- local-only notes for private alignment

Writes:

- one ranked local operating report or triage summary

Forbidden:

- publish
- deploy
- spend
- send outreach
- touch production
- copy local-only details into tracked docs

## Ambient Build Check-In

Purpose: Give Alex one compact operating report when arriving back in Codex.

Reads:

- latest intent
- system-generated intent
- chat/report residue
- repo state
- verification results
- automation reports
- local intent inbox

Writes:

- check-in report
- ranked next moves
- approval requests only when required

Forbidden:

- publish
- deploy
- spend
- send outreach
- touch production
- make public claims

## Weekly Strategy Compiler Loop

Purpose: Compile Motherlabs direction into a seven-day operating plan.

Reads:

- recent intents
- verified work
- proof assets
- known gaps
- revenue lane reports
- skill and validator candidates

Writes:

- seven-day operating plan
- skill candidates
- validator candidates
- automation candidates

Status: report-only until trusted.

## Triage Rule

Automations report findings.

Humans approve outward action.

Validators admit pack changes.

Canon changes require durable evidence.

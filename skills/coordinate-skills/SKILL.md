---
name: coordinate-skills
description: Use when deciding which Motherlabs skill, recipe, validator, automation, or operator lane should run, and in what order.
---

# Coordinate Skills

## Purpose

Coordinate timing.

This skill decides when to use, create, merge, reject, or sequence other skills.

It prevents random skill invocation and keeps Codex operating as a governed compiler agent.

## Coordination Algorithm

Use this order:

```text
intent -> classify -> check law -> browse cookbook -> inspect skills -> select route -> execute -> verify -> promote
```

## Classification

Classify the task as one or more:

- build
- validation
- emitter
- runtime pack
- self-hosting
- governance
- research
- product
- proof
- revenue
- automation
- local operating knowledge
- intent
- ambient build
- skill system

## Routing Rules

Use action-expander first for consequential tasks.

Use compile-intent when raw intent must become classified context or a routed action candidate before execution.

Use ambient-build-loop when Alex is checking in, when chat/report residue must become a short operating report, or when system-generated intent must be ranked.

Use motherforge-compiler-governance for compiler, validator, emitter, runtime pack, self-hosting, admission, and branch-policy work.

Use skill-excavator when a missing or emerging skill need is suspected but not yet admitted as a real method.

Use create-skill-system when skill-excavator recommends `create` or repeated structure is already proven.

Use merge-skills when methods overlap or conflict.

Use cookbook recipes when the work needs a known pattern but not a new skill.

Use validators when a failure class should become an admission gate.

Use automation candidates when the method is stable and cadence is useful.

Use local-only notes for alignment, not public output.

## Timing Rules

Create after repetition, not after first inspiration.

Excavate before creation.

Merge after overlap causes confusion, not before.

Automate after the method is stable, not while it needs steering.

Validate before admission.

Emit after validation.

Publish never happens without explicit approval.

## Stop Conditions

Stop and report when:

- no existing route fits and the workflow is not yet repeated
- source truth conflicts
- authority is unclear
- a proposed skill would bypass validators
- a proposed automation would touch live outward surfaces

## Final Report

Report:

- classification
- route selected
- skills used
- skills rejected
- verification run
- promotion target
- carrying forward

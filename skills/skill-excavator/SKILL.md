---
name: skill-excavator
description: Use when detecting missing, overlapping, or premature skills from existing Motherlabs structure before creating, merging, automating, or rejecting a method.
---

# Skill Excavator

## Purpose

Excavate necessary skills from structure.

Do not create skills from inspiration.
Excavate skills from repeated structure.

This skill recommends. It does not create, merge, or automate by itself.

## Position

Use this skill between coordination and creation:

```text
action-expander -> coordinate-skills -> skill-excavator -> create / merge / recipe / automation / reject
```

## Required Inspection

Inspect:

- existing skills
- cookbook recipes
- automation candidates
- failure ledger
- AGENTS.md
- recent docs or reports where present
- local-only notes only for private alignment, never public copying

## Excavation Algorithm

1. Name the structural pressure.
2. Find repeated work, repeated failure, repeated confusion, or repeated routing friction.
3. Check existing skills and cookbook recipes.
4. Check whether the pressure is one-off inspiration or repeated structure.
5. Identify overlap with existing methods.
6. Define the proof gate that would show the method works.
7. Recommend exactly one outcome:

```text
create
merge
recipe
automation
reject
```

## Candidate Report

Output this report shape:

```text
needed_skill:
reason:
structural_pressure:
trigger:
non_trigger:
existing_overlap:
risk:
proof_gate:
recommendation: create | merge | recipe | automation | reject
confidence: low | medium | high
```

## Recommendation Rules

Recommend `create` only when repeated structure is clear and no existing skill or recipe covers it.

Recommend `recipe` when the method is useful but not strong enough for a skill.

Recommend `merge` when overlap or conflict exists.

Recommend `automation` only when the method is already stable and cadence is useful.

Recommend `reject` when the pressure is inspiration, one-off work, unclear, unsafe, or already covered.

## Stop Conditions

Stop and report when:

- source truth conflicts
- local-only information would need to be copied into tracked docs
- authority is unclear
- the proposed method would bypass validators
- the proposed method would authorize live outward action

## Final Report

Report:

- structure inspected
- pressure found
- candidate report
- rejected outcomes
- verification run
- carrying forward

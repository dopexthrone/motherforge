---
name: create-skill-system
description: Use when turning a repeated Motherlabs workflow into a governed skill, recipe, validator, or automation candidate.
---

# Create Skill System

## Purpose

Create a skill only when the workflow is repeated, consequential, and not already covered by an existing skill or cookbook recipe.

Skills are operating methods, not idea storage.

Do not create skills from inspiration.
Excavate skills from repeated structure.

## Creation Algorithm

1. Name the repeated workflow.
2. Check whether skill-excavator has recommended `create`, or perform the same excavation check before writing.
3. Check AGENTS.md, docs/system-cookbook.md, and skills/ for an existing route.
4. Define the trigger phrase and negative trigger.
5. Define authority, allowed actions, forbidden actions, stop conditions, and proof gates.
6. Define required inputs and expected outputs.
7. Add examples only when they reduce ambiguity.
8. Add verification: docs check, fixture, validator, smoke test, or final-verify run.
9. Add cookbook entry if the workflow should be browsable.

## Skill Contract

Every new skill must include:

- name
- description
- purpose
- trigger conditions
- non-trigger conditions
- required grounding
- workflow
- stop conditions
- verification
- final report shape

## Rejection Rules

Do not create a skill when:

- one existing skill already covers the workflow
- the work is a one-off decision
- the workflow is not yet understood
- skill-excavator would recommend recipe, merge, automation, or reject
- the skill would bypass validators
- the skill would authorize live outward actions
- a cookbook recipe is enough

## Promotion Rule

Repeated action becomes recipe.

Repeated recipe becomes skill.

Repeated failure becomes validator.

Repeated safe cadence becomes automation.

## Final Report

Report:

- workflow captured
- existing routes checked
- skill created or rejected
- verification run
- carrying forward

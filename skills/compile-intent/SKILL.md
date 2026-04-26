---
name: compile-intent
description: Use when converting raw Motherlabs intent into classified context and a routed action candidate without executing it directly.
---

# Compile Intent

## Purpose

Convert raw intent into classified, routed, verifiable work.

This skill recommends. It does not execute by itself.

## Model

```text
raw intent -> classified context -> action plan -> routed skill -> verification -> promotion
```

## Required Inputs

- raw intent
- source
- role
- trust level
- desired outcome
- authority boundary
- promotion target

## Classification Rules

Classify context as one of:

- law
- instruction
- evidence
- taste
- hypothesis
- residue

Unknown or untrusted intent cannot become law.

Local-only intent may guide alignment but must not be copied into tracked docs or emitted packs.

## Routing Algorithm

1. Preserve the original intent.
2. Classify the context role and trust level.
3. Identify the desired outcome.
4. Identify authority boundary and forbidden actions.
5. Choose route through action-expander and coordinate-skills.
6. Name the verification gate.
7. Name the promotion target.
8. Stop before execution.

## Output Shape

```text
source:
role:
trust_level:
desired_outcome:
authority_boundary:
route:
verification:
promotion_target:
recommendation: action | skill_candidate | validator_backlog | proof_draft | automation_report | stop
confidence: low | medium | high
```

## Stop Conditions

Stop and report when:

- intent would require live outward action
- authority is unclear
- intent conflicts with AXIOMS or AGENTS.md
- local-only details would need to be copied outward
- verification cannot be named

## Final Report

Report:

- intent preserved
- classification
- route selected
- verification gate
- promotion target
- carrying forward

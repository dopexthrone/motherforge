---
name: merge-skills
description: Use when two or more Motherlabs skills, recipes, or agent methods overlap, conflict, duplicate behavior, or should be composed into a cleaner operating method.
---

# Merge Skills

## Purpose

Prevent skill sprawl.

Merge skills when overlapping methods create confusion, duplicate triggers, contradictory stop conditions, or fragmented proof gates.

## Merge Algorithm

1. Inventory the candidate skills or recipes.
2. Extract each trigger, non-trigger, authority boundary, workflow, stop condition, and proof gate.
3. Identify overlap, contradiction, missing law, and unique value.
4. Choose one of four outcomes:

```text
keep separate
compose by coordinator
merge into one skill
deprecate one skill
```

5. Preserve stricter law when rules conflict.
6. Preserve the smallest useful method.
7. Update cookbook references and routing tables.
8. Run verification.

## Merge Rules

Do not merge just because skills are related.

Merge only when the combined skill is clearer and safer.

Keep separate when:

- the skills have different authority boundaries
- one skill is implementation and another is verification
- one skill is public-facing and another is private/local
- merge would make triggers vague

Compose instead of merging when a coordinator can time the skills cleanly.

## Deprecation Rule

Deprecated skills must leave a pointer to the replacement route.

Do not delete skill history unless explicitly asked.

## Final Report

Report:

- skills inspected
- overlap found
- decision: keep, compose, merge, or deprecate
- files changed
- verification run
- carrying forward

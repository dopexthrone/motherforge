---
name: add-validator
description: Use when adding or strengthening MotherForge validation rules and failing fixtures.
---

# Add Validator Skill

Validators are admission gates, not documentation.

## Required behavior

Every new validator must:
- map to a product law or AXIOM
- include at least one passing fixture
- include at least one failing fixture
- return path, severity, problem, and remediation
- avoid mutating source specs

## Forbidden

Do not add a validator that only checks file existence when semantic fields are required.
Do not turn unknown context into law.
Do not silently downgrade high-risk permission failures.

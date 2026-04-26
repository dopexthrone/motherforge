---
name: validate-agent-system
description: Use when implementing pack validation, security validation, completeness checks, permission checks, and admission reports.
---

# Validate Agent System Skill

Validation is the product's core value.

Generation is not success.
Admission is success.

## Validator requirements

Every validation failure must include:
- path
- severity
- problem
- remediation

## Must fail when

- missing agents
- missing verification rules
- missing governance rules
- missing tool policy
- high-risk tool lacks rationale
- high-risk tool lacks audit rule
- context source lacks role
- context source lacks trust level
- generated pack lacks manifest
- generated pack lacks integrity report
- output is nondeterministic

## Final evidence

Report:
- validators changed
- new failure cases
- test fixtures added
- false-positive risk
- false-negative risk

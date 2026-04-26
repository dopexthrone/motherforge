---
name: self-host-improvement
description: Use when MotherForge emits or validates packs intended to improve MotherForge itself.
---

# Self-Host Improvement Skill

Self-hosting is allowed only after the compiler kernel can validate its own generated pack.

## Rules

1. The generated self-pack must preserve AXIOMS.
2. The self-pack must not expand v0 scope.
3. The self-pack must include an integrity report.
4. The self-pack must include an audit event.
5. The self-pack must be validated before admission.

## Stop condition

If a self-pack changes law, propose an AXIOMS delta instead of applying it silently.

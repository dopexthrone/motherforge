---
name: add-emitter
description: Use when adding or modifying target runtime emitters for Codex, Claude Code, Kimi, Cursor, or generic MCP packs.
---

# Add Emitter Skill

Emitters translate core IR into runtime-specific artifacts.

## Core law

Engine-specific concepts must not leak into core IR.

## Required behavior

Each emitter must:
- read canonical IR
- write deterministic artifacts
- preserve permissions
- preserve context roles
- preserve verification rules
- include generated notice
- produce engine compatibility report

## Forbidden

Do not make the Claude emitter define the ontology.
Do not make the Codex emitter define the ontology.
Do not silently drop governance rules.

## Final evidence

Report:
- target engine
- files emitted
- rules preserved
- unsupported features
- tests added

---
name: agent-native-compiler-surface
description: Use when designing or implementing Ada/MotherForge interfaces for AI agents, headless execution, public compiler previews, CLI/TUI workbench surfaces, or machine-readable reports.
---

# Agent-Native Compiler Surface Skill

Use this skill when work touches:

- CLI command contracts
- machine-readable reports
- headless agent usage
- MCP or SDK surfaces
- public instant-value website output
- TUI/workbench inspection
- executor handoff artifacts

## Core Law

AI agents are primary users.

The human is the semantic authority and economic buyer. The agent is the operational user. The interface must serve both without mixing their needs.

## Required Separation

Keep these surfaces distinct:

- kernel truth: specs, IR, validators, audit
- agent surface: CLI, YAML/JSON reports, schemas, next actions
- human surface: summaries, TUI, graph workbench, public markdown
- executor surface: Codex, Claude, Kimi, Cursor, MCP packs

Do not make the website the source of truth.
Do not make the TUI the source of truth.
Do not make an emitter define core semantics.

## Report Requirements

Every machine-readable report should include:

- schema version
- pack name
- state
- inputs
- outputs
- findings
- approval requirement
- evidence
- next action
- stop condition

## Public Surface Rule

Public website output is a draft brief.

It can be useful and delightful, but it must not claim admission. Only the local compiler validates and admits packs.

## Final Evidence

Report:

- which surface changed
- agent-readable contract changed
- human-readable contract changed
- validation or audit impact
- remaining ambiguity


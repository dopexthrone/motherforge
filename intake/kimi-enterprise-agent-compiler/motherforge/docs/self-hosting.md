# Self-Hosting Guide

## Overview

MotherForge can compile its own agent system definitions. This enables AI-assisted development of MotherForge itself.

## Quick Start

```bash
# 1. Initialize a workspace
motherforge init motherforge-workspace
cd motherforge-workspace

# 2. Generate the self-pack
motherforge self-pack

# 3. Compile it
motherforge compile motherforge-self

# 4. Validate it
motherforge validate motherforge-self

# 5. Emit for your preferred engine
motherforge emit claude motherforge-self
motherforge emit codex motherforge-self
```

## What is Generated

The `self-pack` command creates:

```
specs/motherforge-self/
├── system.yaml     # System definition for MotherForge
├── agents.yaml     # Agent definitions (Compiler Architect, Pack Verifier, etc.)
├── skills.yaml     # Skills for each agent
├── tools.yaml      # Tool policies for self-development
├── verification.yaml  # Verification rules for self-hosting
├── governance.yaml    # Governance rules for self-development
└── context.yaml       # Context sources (source code, docs)
```

## Agents in the Self-Pack

The self-pack defines these agents:

1. **Compiler Architect** — Designs and maintains compiler internals
2. **Pack Verifier** — Runs quality assurance on all changes
3. **Governance Reviewer** — Enforces security and governance
4. **Engine Adapter Engineer** — Maintains engine-specific emitters
5. **Documentation Distiller** — Keeps docs and examples in sync

See [AGENTS.md](../AGENTS.md) for full agent definitions.

## Using the Self-Pack with Claude Code

The self-pack integrates with Claude Code via [CLAUDE.md](../CLAUDE.md):

1. Place `CLAUDE.md` in your project root
2. Run `motherforge self-pack` to generate current specs
3. Claude Code reads the agent definitions and follows governance rules
4. All actions are constrained by the tool policies and forbidden actions

## Iterative Development

When developing MotherForge with AI assistance:

1. **Start** with `motherforge self-pack` to capture current state
2. **Edit** specs to add or modify agents
3. **Compile** with `motherforge compile motherforge-self`
4. **Validate** with `motherforge validate motherforge-self`
5. **Emit** for your engine with `motherforge emit <engine> motherforge-self`
6. **Iterate** based on validation findings

## Governance for Self-Hosting

Self-hosting operates at **High** risk level with these constraints:

- All writes to `src/` require passing tests
- Shell and network access are denied
- All changes are audited
- Breaking changes require human approval

## Troubleshooting

### Self-pack fails to generate

Check that:
- You're in a MotherForge workspace (`.motherforge/` exists)
- The workspace was initialized with `motherforge init`
- You have write permission to `specs/`

### Validation fails on self-pack

Common issues:
- Missing agent definitions → Add required agents to `agents.yaml`
- Missing forbidden_actions → Every agent must have forbidden_actions
- Governance rule violations → Review and fix governance rules

### Emit produces empty output

Check that:
- The pack compiled successfully
- The target engine is supported
- The IR has content (non-empty agents, skills, etc.)

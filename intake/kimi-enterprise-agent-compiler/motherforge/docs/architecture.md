# Architecture

## System Design

MotherForge follows a compiler pipeline architecture with clear separation between parsing, validation, compilation, and emission stages.

## Pipeline

```
Input YAML Specs
       │
       ▼
┌──────────────┐
│    Parser    │  ← Deserializes YAML into domain types
└──────┬───────┘
       │
       ▼
┌──────────────┐
│  Normalizer  │  ← Resolves refs, applies defaults, validates invariants
└──────┬───────┘
       │
       ▼
┌──────────────┐
│  Validator   │  ← Multi-dimensional validation (structural, security, etc.)
└──────┬───────┘
       │
       ▼
┌──────────────┐
│      IR      │  ← AgentSystemIR: the resolved, validated intermediate representation
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   Compiler   │  ← Generates pack manifest, integrity report
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   Emitter    │  ← Engine-specific adapter produces final output
└──────────────┘
```

## Module Responsibilities

### domain/
Core type definitions. Zero business logic. Contains:
- `AgentSystem` — Top-level system definition
- `Agent` — Individual agent with responsibilities and constraints
- `Skill` — Callable capability with trigger and invocation mode
- `ToolPolicy` — Permission matrix for tools
- `VerificationRule` — Quality and security checks
- `GovernanceRule` — Enterprise enforcement rules
- `ContextSource` — External knowledge sources
- `Pack` — Compiled output with manifest and integrity report

### ir/
Intermediate representation pipeline:
- `parser` — YAML → domain types
- `normalizer` — Reference resolution, default application
- `resolver` — Cross-reference validation
- `admission` — Gate checks before IR is accepted

### validators/
Validation dimensions:
- `structural` — Required fields, valid YAML, no duplicates
- `security` — Forbidden actions, tool permissions, secrets
- `completeness` — All references resolve, all policies cover agents
- `engine_compat` — Feature availability per engine
- `enterprise` — Governance compliance, audit coverage

### compiler/
Pack generation:
- `compile` — Main compilation orchestrator
- `manifest` — Pack manifest generation
- `templates` — Template engine for output files

### emitters/
Engine adapters:
- `codex` — OpenAI Codex JSON format
- `claude` — Anthropic Claude markdown format
- `kimi` — Moonshot Kimi JSON format
- `cursor` — Cursor IDE markdown format
- `generic` — Engine-agnostic YAML format
- `mcp` — Model Context Protocol format

### storage/
Filesystem abstraction:
- `fs` — File I/O operations
- `project` — Workspace discovery and management

### tui/
Terminal user interface (ratatui):
- `app` — Main application loop and state
- `views/` — Per-tab rendering functions
- Zero business logic — presentation only

### audit/
Audit trail:
- `ledger` — Append-only audit log
- Event recording for compile, validate, emit operations

## Data Flow

1. User runs `motherforge compile my-pack`
2. `storage::fs` reads YAML files from `specs/my-pack/`
3. `ir::parser` deserializes into `AgentSystemIR`
4. `ir::normalizer` resolves and validates the IR
5. `validators` run all checks, producing `ValidationReport`
6. `compiler` generates the `Pack` with `IntegrityReport`
7. `storage::fs` writes output to `packs/my-pack/`
8. `audit::ledger` records the event

## Design Principles

1. **Immutable specs** — Source YAML is never modified in place
2. **Validation gates** — No compilation without passing validation
3. **Audit everything** — Every operation is logged
4. **Engine agnostic** — IR is engine-independent
5. **Zero TUI logic** — UI has no business logic
6. **Fail fast** — Errors are caught at compile time, not runtime

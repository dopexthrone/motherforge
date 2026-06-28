# MotherForge

**Enterprise-grade agent-system compiler.** Turn declarative YAML specs into validated, auditable agent packs for any AI engine.

> One source of truth. Any engine. Production-ready governance.

## Table of Contents

- [Overview](#overview)
- [Architecture](#architecture)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [CLI Commands](#cli-commands)
- [Pack Format](#pack-format)
- [Validation Rules](#validation-rules)
- [Security Model](#security-model)
- [Self-Hosting](#self-hosting)
- [Engine Targets](#engine-targets)
- [License](#license)

## Overview

MotherForge compiles declarative agent system specifications into engine-ready artifacts. Define your agents, skills, tool policies, verification rules, and governance constraints in YAML. MotherForge validates, compiles, and emits optimized packs for Codex, Claude, Kimi, Cursor, and generic targets.

```
 specs/          →   IR (Intermediate   →   Engine Packs
( your YAML )         Representation)        (codex, claude, kimi, ...)
```

### Key Features

- **Declarative specs** — Define everything in structured YAML
- **Multi-engine** — Emit to Codex, Claude, Kimi, Cursor, or generic
- **Validation** — Structural, security, completeness, and engine-compatibility checks
- **Governance** — Enforce enterprise rules across all agent systems
- **Audit trail** — Full traceability of every compile, validate, and emit
- **Self-hosting** — MotherForge compiles its own agent definitions
- **TUI** — Interactive terminal interface for inspecting packs

## Architecture

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Specs     │───▶│  Parser     │───▶│ Normalizer  │───▶│  Validator  │
│  (YAML)     │    │             │    │             │    │   Engine    │
└─────────────┘    └─────────────┘    └─────────────┘    └──────┬──────┘
                                                                 │
┌─────────────┐    ┌─────────────┐    ┌─────────────┐           │
│   Emit      │◀───│  Compiler   │◀───│     IR      │◀──────────┘
│  Engine     │    │  Engine     │    │ (resolved)  │
│  Adapter    │    │             │    │             │
└─────────────┘    └─────────────┘    └─────────────┘

┌─────────────┐    ┌─────────────┐
│  Governance │    │   Audit     │
│   Engine    │    │   Ledger    │
└─────────────┘    └─────────────┘
```

1. **Specs** — YAML files define the agent system (agents, skills, tools, governance)
2. **Parser** — Reads and deserializes YAML into domain types
3. **Normalizer** — Resolves references, applies defaults, enforces invariants
4. **Validator** — Runs structural, security, completeness, and engine-compatibility checks
5. **IR** — The intermediate representation: a fully resolved, validated agent system
6. **Compiler** — Generates the pack manifest and integrity report
7. **Emit Engine** — Adapts the IR for each target engine
8. **Governance Engine** — Enforces enterprise-wide rules
9. **Audit Ledger** — Records every operation for traceability

## Installation

### From Source

```bash
git clone https://github.com/example/motherforge.git
cd motherforge
cargo install --path .
```

### Prerequisites

- Rust 1.75+ (install via [rustup](https://rustup.rs/))
- `cargo` build tool

### Verify Installation

```bash
motherforge --version
motherforge --help
```

## Quick Start

### 1. Initialize a Workspace

```bash
motherforge init my-agent-project
cd my-agent-project
```

This creates:
```
my-agent-project/
├── .motherforge/
│   ├── config.yaml
│   └── audit.jsonl
├── packs/
└── specs/
```

### 2. Create a New Pack

```bash
motherforge new-pack tattoo-studio-agent-system
```

This scaffolds spec files in `specs/tattoo-studio-agent-system/`.

### 3. Edit Your Specs

Edit the YAML files in `specs/tattoo-studio-agent-system/` to define your agents, skills, tools, and governance rules.

### 4. Compile

```bash
motherforge compile tattoo-studio-agent-system
```

### 5. Validate

```bash
motherforge validate tattoo-studio-agent-system
```

### 6. Emit for Your Engine

```bash
motherforge emit claude tattoo-studio-agent-system
motherforge emit codex tattoo-studio-agent-system
motherforge emit kimi tattoo-studio-agent-system
```

## CLI Commands

### `init <project>`
Initialize a new MotherForge workspace.

```bash
motherforge init my-project
# Creates: ./my-project/.motherforge/, ./my-project/packs/, ./my-project/specs/
```

### `new-pack <name>`
Create a new pack scaffold with default spec files.

```bash
motherforge new-pack my-agent-system
# Creates: specs/my-agent-system/{system.yaml,agents.yaml,skills.yaml,tools.yaml,verification.yaml,governance.yaml,context.yaml}
```

### `compile <pack>`
Compile a pack from specs into the intermediate representation.

```bash
motherforge compile my-agent-system
# Output: packs/my-agent-system/
```

### `validate <pack>`
Validate a pack against all governance and structural rules.

```bash
motherforge validate my-agent-system
# Output: Validation report with passed/failed/warning counts
```

### `emit <engine> <pack>`
Emit a compiled pack for a specific engine target.

```bash
motherforge emit claude my-agent-system
motherforge emit codex my-agent-system
motherforge emit kimi my-agent-system
motherforge emit cursor my-agent-system
motherforge emit generic my-agent-system
```

### `inspect <pack>`
Inspect a pack's contents and metadata (launches TUI).

```bash
motherforge inspect my-agent-system
```

### `self-pack`
Generate a self-hosting pack for MotherForge itself.

```bash
motherforge self-pack
# Creates: specs/motherforge-self/
```

### `audit <pack>`
View the audit trail for a pack.

```bash
motherforge audit my-agent-system
```

### `schema`
Output JSON schemas for all domain types.

```bash
motherforge schema
```

## Pack Format

A pack is defined by a set of YAML spec files in `specs/<pack-name>/`:

### `system.yaml` — System Definition

```yaml
name: "tattoo-studio-agent-system"
purpose: "Local business operations for a tattoo studio"
domain: "small-business"
risk_level: medium
target_engines:
  - claude
  - codex
authority_boundary: "This system may only interact with scheduling, client communication, and content planning tools. No financial transactions or medical advice."
success_criteria:
  - "All bookings handled within 5 minutes"
  - "Client follow-ups sent within 24 hours"
operators:
  - "studio-owner@example.com"
```

### `agents.yaml` — Agent Definitions

```yaml
- name: "Booking Intake Agent"
  role: "intake"
  purpose: "Handle appointment scheduling"
  responsibilities:
    - "Process booking requests"
    - "Check availability"
  allowed_tools:
    - "read"
    - "write"
  forbidden_actions:
    - "Autonomous refunds"
    - "Modify confirmed bookings without approval"
```

### `skills.yaml` — Skill Definitions

```yaml
- name: "schedule-appointment"
  description: "Schedule a new appointment"
  trigger: "client requests booking"
  invocation_mode: human_gated
  instructions: "Check calendar, propose slots, confirm with client"
  expected_outputs:
    - "confirmed appointment"
```

### `tools.yaml` — Tool Policies

```yaml
- tool_name: "read"
  tool_kind: "filesystem"
  allowed: true
  permission_level: read
  human_approval_required: false
  audit_required: false
- tool_name: "shell"
  tool_kind: "execution"
  allowed: false
  permission_level: deny
  human_approval_required: true
  audit_required: true
```

### `verification.yaml` — Verification Rules

```yaml
- name: "has-forbidden-actions"
  severity: error
  check_type: security
  deterministic: true
  instruction: "Every agent must have forbidden_actions defined"
```

### `governance.yaml` — Governance Rules

```yaml
- name: "no-shell-auto"
  rule: "Shell access requires human approval"
  enforcement: block
  escalation: "human-review"
```

### `context.yaml` — Context Sources

```yaml
- name: "system-specs"
  kind: "yaml"
  path_or_uri: "specs/"
  trust_level: internal
  role: law
```

## Validation Rules

MotherForge runs validators across multiple dimensions:

### Structural Validation
- All required spec files present
- Valid YAML syntax
- Required fields populated
- No duplicate IDs or names

### Security Validation
- Every agent has `forbidden_actions` defined
- High-risk tools require human approval
- Shell/network access is explicitly justified
- Secrets are never in plain text

### Completeness Validation
- All referenced skills have definitions
- All referenced tools have policies
- Context sources are reachable
- Verification rules are actionable

### Engine Compatibility
- All features are supported by target engines
- Tool permissions map to engine capabilities
- Invocation modes are valid for the engine

### Enterprise Validation
- Governance rules are enforced
- Audit requirements are met
- Risk level justifies tool permissions
- Authority boundary is defined

## Security Model

MotherForge implements defense in depth:

### 1. Declarative Constraints
Agent capabilities are constrained at the specification level, not runtime.

### 2. Forbidden Actions
Every agent must declare what it cannot do. This is a required field.

### 3. Tool Permission Matrix
Tools are classified by risk level and require escalating approval:

| Permission | Approval Required | Audit Required |
|------------|------------------|----------------|
| read       | No               | Optional       |
| write      | Yes              | Yes            |
| shell      | Yes              | Yes            |
| network    | Yes              | Yes            |
| delete     | Yes              | Yes            |
| secret     | Yes              | Yes            |
| deploy     | Yes              | Yes            |

### 4. Governance Enforcement
Governance rules can be advisory, warning, blocking, or escalating.

### 5. Audit Trail
Every compile, validate, and emit operation is logged with input/output hashes.

## Self-Hosting

MotherForge can compile its own agent definitions:

```bash
motherforge init motherforge-workspace
cd motherforge-workspace
motherforge self-pack
motherforge compile motherforge-self
motherforge validate motherforge-self
```

This generates an agent system pack that describes MotherForge's own architecture, agents, and governance — useful for AI-assisted development on the project itself.

See [docs/self-hosting.md](docs/self-hosting.md) for detailed instructions.

## Engine Targets

| Engine   | Format     | Features                              |
|----------|------------|---------------------------------------|
| Codex    | JSON       | Full tool call support                |
| Claude   | Markdown   | Rich instructions, system prompts     |
| Kimi     | JSON       | Context-optimized output              |
| Cursor   | Markdown   | IDE-integrated rules                  |
| Generic  | YAML       | Engine-agnostic fallback              |

See [docs/engine-adapters.md](docs/engine-adapters.md) for adapter-specific details.

## Documentation

- [Architecture](docs/architecture.md) — System architecture and design decisions
- [IR Specification](docs/ir.md) — Intermediate representation format
- [Pack Format](docs/pack-format.md) — Detailed pack format specification
- [Security Model](docs/security-model.md) — Security architecture and threat model
- [Engine Adapters](docs/engine-adapters.md) — Engine-specific adapter documentation
- [Self-Hosting](docs/self-hosting.md) — Self-hosting guide
- [AGENTS.md](AGENTS.md) — MotherForge's own agent system
- [CLAUDE.md](CLAUDE.md) — Claude Code integration instructions

## License

This imported candidate package follows the repository root license.

It is not separately admitted or published as an open-source crate.

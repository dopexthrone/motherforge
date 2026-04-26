# Pack Format Specification

## Overview

A MotherForge **pack** is a compiled agent system ready for emission to engine targets. It consists of:

1. **Specs** — Source YAML files in `specs/<pack-name>/`
2. **Compiled output** — Generated files in `packs/<pack-name>/`
3. **Manifest** — `manifest.json` describing the pack
4. **Integrity report** — `integrity.json` with validation results
5. **Emitted files** — Engine-specific output in `packs/<pack-name>/.emitted/<engine>/`

## Directory Structure

```
<workspace>/
├── .motherforge/
│   ├── config.yaml
│   └── audit.jsonl
├── packs/
│   └── <pack-name>/
│       ├── manifest.json
│       ├── integrity.json
│       ├── reports/
│       │   └── validation.json
│       ├── generated/
│       │   ├── agents.md
│       │   ├── skills.md
│       │   ├── tools.md
│       │   └── system.md
│       └── .emitted/
│           ├── codex/
│           ├── claude/
│           ├── kimi/
│           ├── cursor/
│           └── generic/
└── specs/
    └── <pack-name>/
        ├── system.yaml
        ├── agents.yaml
        ├── skills.yaml
        ├── tools.yaml
        ├── verification.yaml
        ├── governance.yaml
        └── context.yaml
```

## Spec Files

### system.yaml

The root system definition. Required fields:

```yaml
name: "pack-name"           # Required: pack identifier
purpose: "What this does"   # Required: one-line description
domain: "industry"          # Required: domain category
risk_level: low             # Required: low | medium | high | critical
target_engines:             # Required: at least one
  - claude
  - codex
authority_boundary: "..."   # Required: scope boundaries
success_criteria:           # Required: at least one
  - "Criterion 1"
operators:                  # Required: at least one operator
  - "ops@example.com"
```

### agents.yaml

Array of agent definitions:

```yaml
- name: "Agent Name"
  role: "role-type"
  purpose: "What this agent does"
  responsibilities:
    - "Responsibility 1"
  allowed_tools:
    - "read"
    - "write"
  forbidden_actions:
    - "Must have at least one"
  required_inputs:
    - "Input 1"
  emitted_outputs:
    - "Output 1"
  memory_policy: "ephemeral"
  isolation_policy: "none"
```

### skills.yaml

Array of skill definitions:

```yaml
- name: "skill-name"
  description: "What this skill does"
  trigger: "When to invoke"
  invocation_mode: human_gated  # autonomous | triggered | scheduled | human_gated | review_required
  instructions: "How to execute"
  expected_outputs:
    - "Expected result"
  failure_modes:
    - "What can go wrong"
```

### tools.yaml

Array of tool policies:

```yaml
- tool_name: "tool-name"
  tool_kind: "category"
  allowed: true
  permission_level: read
  human_approval_required: false
  audit_required: false
  network_access: false
  filesystem_access: true
  rationale: "Why this permission level"
  denial_message: "Message when denied"
```

### verification.yaml

Array of verification rules:

```yaml
- name: "rule-name"
  applies_to:
    - "all"
  severity: error
  check_type: security
  deterministic: true
  instruction: "What to check"
  failure_message: "Message on failure"
  remediation: "How to fix"
  required_evidence:
    - "File to check"
```

### governance.yaml

Array of governance rules:

```yaml
- name: "rule-name"
  rule: "The rule text"
  rationale: "Why this rule exists"
  enforcement: block
  escalation: "What happens on violation"
  audit_event: "Event to log"
```

### context.yaml

Array of context sources:

```yaml
- name: "source-name"
  kind: "yaml"
  path_or_uri: "path/"
  trust_level: internal
  role: law
  freshness_policy: "on_compile"
  admission_policy: "static"
```

## Manifest

The `manifest.json` is generated during compilation:

```json
{
  "pack_id": "uuid",
  "system_name": "pack-name",
  "version": "0.1.0",
  "created_at": "2024-01-01T00:00:00Z",
  "target_engines": ["claude", "codex"],
  "files": ["agents.md", "skills.md", "tools.md", "system.md"]
}
```

## Integrity Report

The `integrity.json` documents validation results:

```json
{
  "status": "Pass",
  "checks_passed": 12,
  "checks_failed": 0,
  "checks_warned": 1,
  "input_hash": "sha256...",
  "output_hash": "sha256...",
  "findings": []
}
```

## Validation Report

The `reports/validation.json` contains detailed findings:

```json
{
  "pack_name": "pack-name",
  "validated_at": "2024-01-01T00:00:00Z",
  "overall_status": "Admitted",
  "findings": [],
  "summary": {
    "total_checks": 15,
    "passed": 12,
    "failed": 0,
    "warnings": 1,
    "missing": 2
  }
}
```

## Versioning

Packs follow semantic versioning:
- **Patch** (0.0.x) — Spec corrections, documentation updates
- **Minor** (0.x.0) — New agents, skills, non-breaking changes
- **Major** (x.0.0) — Breaking changes to governance, permissions, architecture

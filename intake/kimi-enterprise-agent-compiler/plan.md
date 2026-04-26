# MotherForge Build Plan

## Overview
Build an enterprise-grade, local-first agent-system compiler in Rust.
MotherForge compiles human intent (YAML specs) into validated, portable agent-system packs
for Claude Code, Codex CLI, Kimi, Cursor, and MCP runtimes.

## Architecture
- **Core**: Compiler kernel with domain model, IR, validators, emitters
- **TUI**: ratatui-based inspection interface (read-only in v0)
- **CLI**: clap-based commands
- **Storage**: Filesystem-first, deterministic, portable
- **Audit**: Append-only JSONL ledger

## Stages

### Phase 1: Skeleton
- Create Rust workspace structure
- All module files with stubs
- CLI commands with clap
- Basic Cargo.toml with all dependencies
- Directory structure

### Phase 2: Domain Model & IR (Lane 1)
- Core types: AgentSystem, Agent, Skill, ToolPolicy, VerificationRule, GovernanceRule, ContextSource, Pack, AuditEvent
- ContextRole enum (law, instruction, evidence, taste, hypothesis, residue)
- TrustLevel enum (trusted, internal, external, untrusted, unknown)
- YAML serialization/deserialization
- JSON Schema generation (schemars)
- IR parser, normalizer, resolver, admission

### Phase 3: CLI & Storage (Lane 2)
- init, new-pack, compile, validate, emit, inspect, self-pack, audit, schema commands
- Filesystem storage implementation
- Project workspace management

### Phase 4: Compiler & Templates (Lane 3)
- Compile specs into pack directory
- Generate manifest.yaml, README.md, AGENTS.md, CLAUDE.md, KIMI.md, CURSOR.md
- Generate specs/, agents/, skills/, policies/, scripts/, reports/
- Deterministic output ordering

### Phase 5: Validators (Lane 4)
- Structural validator
- Security validator
- Completeness validator
- Engine compatibility validator
- Enterprise validator
- ValidationReport with detailed failures

### Phase 6: Emitters (Lane 5)
- Codex emitter (.codex/, AGENTS.md, prompts/)
- Claude emitter (.claude/, CLAUDE.md, agents/, skills/, hooks/)
- Kimi emitter (.kimi/, KIMI.md, agents/, swarm.yaml, tasks/)
- Cursor emitter (.cursor/rules/, CURSOR.md)
- Generic emitter (plain Markdown/YAML, MCP-friendly)

### Phase 7: TUI (Lane 6)
- ratatui app framework
- Views: Home, PackOverview, Ontology, Agents, Skills, Tools, Verification, Governance, Audit, Emit, Report
- Read-only inspection
- No business logic in TUI

### Phase 8: Audit (Lane 7)
- JSONL append-only audit ledger
- Hash generation for inputs/outputs
- Integrity report generation

### Phase 9: Self-Pack (Lane 8)
- motherforge self-pack command
- Generate motherforge-self/ with 7 agents
- Include skills, governance, verification, tool policies
- Validate generated self-pack

### Phase 10: Examples & Docs (Lane 9)
- tattoo-studio-agent-system example
- software-factory-agent-system example
- README.md, AGENTS.md, CLAUDE.md
- docs/: architecture.md, ir.md, pack-format.md, security-model.md, engine-adapters.md, self-hosting.md

### Phase 11: Tests & Integration (Lane 10)
- CLI tests with assert_cmd
- Snapshot tests with insta
- Deterministic output tests
- Final verification script
- cargo fmt, clippy, test

## Key Principles
- Deterministic output (sorted, stable ordering)
- Local-first (no network, no cloud)
- Validation-first (no generation without admission)
- Engine-neutral core IR
- Safe defaults (read-only, no shell auto-approval)
- Audit everything
- No hidden magic

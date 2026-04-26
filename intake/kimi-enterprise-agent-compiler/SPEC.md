# MotherForge SPEC.md
## Version: 0.1.0
## Status: Interface Freeze

---

## 1. Product Definition

MotherForge is a local-first compiler workbench for designing, validating, auditing, and exporting enterprise-grade agent-system packs.

**One-sentence product:** MotherForge compiles human intent into verified agent-system packs for modern coding-agent runtimes.

**Non-negotiable architecture:**
```
Intent/Spec Input → Canonical Agent-System IR → Validation → Engine Emitters → Generated Pack → Integrity Report → Optional Self-Pack
```

---

## 2. Tech Stack

- **Language**: Rust (edition 2021)
- **TUI**: ratatui
- **Terminal IO**: crossterm
- **CLI**: clap (derive feature)
- **Serialization**: serde, serde_yaml, serde_json
- **JSON Schema**: schemars
- **Error handling**: anyhow, thiserror
- **IDs**: uuid (v4)
- **Timestamps**: chrono
- **Stable ordering**: indexmap
- **Filesystem traversal**: walkdir
- **Testing**: tempfile, insta, assert_cmd

---

## 3. Domain Model

### 3.1 Core Types (ALL lanes use these — frozen)

```rust
// src/domain/ids.rs
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub String);

impl EntityId {
    pub fn new() -> Self { Self(Uuid::new_v4().to_string()) }
}

impl Default for EntityId { fn default() -> Self { Self::new() } }
```

### 3.2 ContextRole (CRITICAL — frozen)

```rust
// src/domain/context.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextRole {
    Law,         // Must be obeyed
    Instruction, // Task-local steering
    Evidence,    // Observed reality
    Taste,       // Preference or style guidance
    Hypothesis,  // Unverified assumption
    Residue,     // Unresolved hole
}
```

### 3.3 TrustLevel (frozen)

```rust
// src/domain/context.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustLevel {
    Trusted,
    Internal,
    External,
    Untrusted,
    Unknown,
}
```

### 3.4 RiskLevel (frozen)

```rust
// src/domain/agent_system.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    #[default]
    Low,
    Medium,
    High,
    Critical,
}
```

### 3.5 PermissionLevel (frozen)

```rust
// src/domain/tool_policy.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    Deny,
    Read,
    Write,
    Shell,
    Network,
    Browser,
    Delete,
    Secret,
    Database,
    Email,
    Payment,
    Deploy,
}
```

### 3.6 EngineTarget (frozen)

```rust
// src/domain/agent_system.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineTarget {
    Codex,
    Claude,
    Kimi,
    Cursor,
    Generic,
}
```

### 3.7 InvocationMode (frozen)

```rust
// src/domain/skill.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvocationMode {
    Autonomous,
    Triggered,
    Scheduled,
    HumanGated,
    ReviewRequired,
}
```

### 3.8 CheckType (frozen)

```rust
// src/domain/verification.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckType {
    Presence,
    Format,
    Determinism,
    Security,
    Completeness,
    Review,
    Test,
    Lint,
    Custom,
}
```

### 3.9 Enforcement (frozen)

```rust
// src/domain/governance.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Enforcement {
    Advisory,
    Warn,
    Block,
    Escalate,
}
```

### 3.10 Severity (frozen)

```rust
// src/domain/verification.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}
```

### 3.11 AgentSystem (frozen)

```rust
// src/domain/agent_system.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSystem {
    pub id: EntityId,
    pub name: String,
    pub purpose: String,
    pub domain: String,
    pub target_engines: Vec<EngineTarget>,
    #[serde(default)]
    pub risk_level: RiskLevel,
    pub authority_boundary: String,
    pub success_criteria: Vec<String>,
    pub operators: Vec<String>,
    #[serde(default = "now")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    #[serde(default = "now")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
```

### 3.12 Agent (frozen)

```rust
// src/domain/agent.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: EntityId,
    pub name: String,
    pub role: String,
    pub purpose: String,
    pub responsibilities: Vec<String>,
    pub allowed_tools: Vec<String>,
    #[serde(default)]
    pub forbidden_tools: Vec<String>,
    #[serde(default)]
    pub forbidden_actions: Vec<String>,
    pub required_inputs: Vec<String>,
    pub emitted_outputs: Vec<String>,
    #[serde(default)]
    pub escalation_rules: Vec<EscalationRule>,
    #[serde(default)]
    pub verification_requirements: Vec<String>,
    pub memory_policy: String,
    pub isolation_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscalationRule {
    pub condition: String,
    pub action: String,
    pub notify: Vec<String>,
}
```

### 3.13 Skill (frozen)

```rust
// src/domain/skill.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: EntityId,
    pub name: String,
    pub description: String,
    pub trigger: String,
    pub invocation_mode: InvocationMode,
    pub instructions: String,
    #[serde(default)]
    pub supporting_files: Vec<String>,
    #[serde(default)]
    pub scripts: Vec<String>,
    pub expected_outputs: Vec<String>,
    #[serde(default)]
    pub failure_modes: Vec<String>,
    #[serde(default)]
    pub engine_compatibility: Vec<EngineTarget>,
}
```

### 3.14 ToolPolicy (frozen)

```rust
// src/domain/tool_policy.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolPolicy {
    pub id: EntityId,
    pub tool_name: String,
    pub tool_kind: String,
    pub allowed: bool,
    pub permission_level: PermissionLevel,
    pub human_approval_required: bool,
    pub audit_required: bool,
    pub network_access: bool,
    pub filesystem_access: bool,
    pub rationale: String,
    pub denial_message: String,
}
```

### 3.15 VerificationRule (frozen)

```rust
// src/domain/verification.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationRule {
    pub id: EntityId,
    pub name: String,
    pub applies_to: Vec<String>,
    pub severity: Severity,
    pub check_type: CheckType,
    pub deterministic: bool,
    pub instruction: String,
    pub failure_message: String,
    pub remediation: String,
    pub required_evidence: Vec<String>,
}
```

### 3.16 GovernanceRule (frozen)

```rust
// src/domain/governance.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceRule {
    pub id: EntityId,
    pub name: String,
    pub rule: String,
    pub rationale: String,
    pub enforcement: Enforcement,
    pub escalation: String,
    pub audit_event: String,
}
```

### 3.17 ContextSource (frozen)

```rust
// src/domain/context.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSource {
    pub id: EntityId,
    pub name: String,
    pub kind: String,
    pub path_or_uri: String,
    pub trust_level: TrustLevel,
    pub role: ContextRole,
    pub freshness_policy: String,
    pub admission_policy: String,
}
```

### 3.18 Pack (frozen)

```rust
// src/domain/pack.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pack {
    pub id: EntityId,
    pub system_id: EntityId,
    pub name: String,
    pub version: String,
    pub target_engines: Vec<EngineTarget>,
    #[serde(default)]
    pub generated_files: Vec<GeneratedFile>,
    pub manifest: PackManifest,
    pub integrity_report: IntegrityReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFile {
    pub path: String,
    pub content_hash: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    pub pack_id: String,
    pub system_name: String,
    pub version: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub target_engines: Vec<EngineTarget>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntegrityReport {
    pub status: IntegrityStatus,
    pub checks_passed: u32,
    pub checks_failed: u32,
    pub checks_warned: u32,
    pub input_hash: String,
    pub output_hash: String,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Finding {
    pub path: String,
    pub problem: String,
    pub severity: Severity,
    pub remediation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IntegrityStatus {
    #[default]
    Pending,
    Pass,
    Fail,
    Warn,
}
```

### 3.19 AuditEvent (frozen)

```rust
// src/domain/audit.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: EntityId,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub action: String,
    pub actor: String,
    pub subject: String,
    pub input_hash: String,
    pub output_hash: String,
    pub decision: String,
    pub reason: String,
}
```

### 3.20 ValidationReport (frozen)

```rust
// src/domain/pack.rs
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ValidationReport {
    pub pack_name: String,
    pub validated_at: chrono::DateTime<chrono::Utc>,
    pub overall_status: ValidationStatus,
    pub findings: Vec<ValidationFinding>,
    pub summary: ValidationSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ValidationStatus {
    #[default]
    Pending,
    Admitted,
    Rejected,
    AdmittedWithWarnings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ValidationFinding {
    pub path: String,
    pub problem: String,
    pub severity: Severity,
    pub remediation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ValidationSummary {
    pub total_checks: u32,
    pub passed: u32,
    pub failed: u32,
    pub warnings: u32,
    pub missing: u32,
}
```

---

## 4. IR Layer

### 4.1 AgentSystemIR

```rust
// src/ir/mod.rs
use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSystemIR {
    pub system: AgentSystem,
    pub agents: Vec<Agent>,
    pub skills: Vec<Skill>,
    pub tool_policies: Vec<ToolPolicy>,
    pub verification_rules: Vec<VerificationRule>,
    pub governance_rules: Vec<GovernanceRule>,
    pub context_sources: Vec<ContextSource>,
}
```

### 4.2 IR Operations

- **Parser**: Parse YAML specs from filesystem into AgentSystemIR
- **Normalizer**: Normalize defaults, deduplicate, sort deterministically
- **Resolver**: Resolve cross-references between entities
- **Admission**: Check IR completeness before compilation

---

## 5. Validator Traits (frozen)

```rust
// src/validators/mod.rs
use crate::domain::*;

pub trait Validator: Send + Sync {
    fn name(&self) -> &'static str;
    fn validate(&self, ir: &AgentSystemIR) -> Vec<ValidationFinding>;
}
```

Built-in validators:
- `StructuralValidator` — required files, required fields
- `SecurityValidator` — permission checks, forbidden actions, high-risk gates
- `CompletenessValidator` — all entities complete, no dangling refs
- `EngineCompatValidator` — engine-specific compatibility
- `EnterpriseValidator` — audit, determinism, trust classification

---

## 6. Engine Emitter Trait (frozen)

```rust
// src/emitters/mod.rs
use crate::domain::*;
use std::collections::HashMap;

pub trait EngineEmitter: Send + Sync {
    fn engine(&self) -> EngineTarget;
    fn emit(&self, ir: &AgentSystemIR, pack: &Pack) -> Result<Vec<EmittedFile>, EmitterError>;
}

#[derive(Debug, Clone)]
pub struct EmittedFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, thiserror::Error)]
pub enum EmitterError {
    #[error("Unsupported engine: {0}")]
    UnsupportedEngine(String),
    #[error("Missing required field: {0}")]
    MissingField(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

---

## 7. Storage Trait (frozen)

```rust
// src/storage/mod.rs
use crate::domain::*;

pub trait Storage: Send + Sync {
    fn read_specs(&self, pack_name: &str) -> anyhow::Result<AgentSystemIR>;
    fn write_pack(&self, pack_name: &str, pack: &Pack, files: &[(String, String)]) -> anyhow::Result<()>;
    fn read_pack(&self, pack_name: &str) -> anyhow::Result<Pack>;
    fn list_packs(&self) -> anyhow::Result<Vec<String>>;
    fn write_audit_event(&self, event: &AuditEvent) -> anyhow::Result<()>;
    fn read_audit_events(&self, pack_name: &str) -> anyhow::Result<Vec<AuditEvent>>;
    fn workspace_root(&self) -> &std::path::Path;
}
```

---

## 8. CLI Commands

```
motherforge init <project>           — Create workspace
motherforge new-pack <name>          — Create pack scaffold
motherforge compile <pack>           — Compile specs → pack
motherforge validate <pack>          — Validate pack
motherforge emit <engine> <pack>     — Emit engine artifacts
motherforge inspect <pack>           — TUI inspection
motherforge self-pack                — Generate self-pack
motherforge audit <pack>             — Print audit trail
motherforge schema                   — Generate JSON schemas
```

---

## 9. Pack Directory Structure (compiled output)

```
<pack-name>/
  manifest.yaml
  README.md
  AGENTS.md
  CLAUDE.md
  KIMI.md
  CURSOR.md
  specs/
    system.yaml
    ontology.yaml
    agents.yaml
    skills.yaml
    tools.yaml
    verification.yaml
    governance.yaml
    context.yaml
  agents/
    <agent>.md
  skills/
    <skill>/
      SKILL.md
      examples/
      scripts/
  policies/
    permissions.yaml
    safety.yaml
    audit.yaml
  scripts/
    validate-pack
    print-context
    emit-codex
    emit-claude
    emit-kimi
    emit-cursor
  reports/
    integrity.json
    integrity.md
```

---

## 10. Validation Rules (MUST implement)

Validation MUST fail if:
- Missing system.yaml
- Missing agents
- Missing verification rules
- Missing governance rules
- Missing tool policy
- Any agent has no forbidden_actions
- Any agent has write/shell/network permission without rationale
- Any skill has no trigger
- Any skill has no expected output
- Any verification rule has no remediation
- Any high-risk action lacks audit_required = true
- Any context source lacks trust_level
- Any context source lacks role
- Any emitted pack lacks manifest
- Any emitted pack lacks integrity report
- Any target engine has unsupported artifacts
- Any generated file is nondeterministic between repeated compiles

---

## 11. Audit Ledger

Location: `<workspace>/.motherforge/audit/events.jsonl`

Format: Append-only JSONL, one AuditEvent per line.

Every compile, validate, emit, and self-pack action MUST write an event.

---

## 12. TUI Views

1. **Home**: list packs, validation status, target engines, last compile
2. **PackOverview**: purpose, risk level, agents, skills, target engines, validation status
3. **Ontology**: entities, relations, context roles
4. **Agents**: role, authority, tools, forbidden actions, outputs, escalation
5. **Skills**: trigger, invocation mode, expected outputs, failure handling
6. **ToolPolicy**: allowed/denied tools, approval requirements, audit requirements
7. **Verification**: rules, severity, deterministic checks, required evidence
8. **Governance**: authority boundaries, safety rules, release gates
9. **Audit**: compile events, validation events, emitted hashes
10. **Emit**: engine selection for export
11. **Report**: integrity report (PASS/FAIL/WARN/MISSING/REMEDIATION)

---

## 13. Determinism Requirements

1. All collections MUST use sorted order (BTreeMap, BTreeSet, or Vec sorted by id/name)
2. UUIDs generated during compilation MUST be derived from input content (deterministic UUID v5)
3. Timestamps in generated content MUST be frozen to a constant in tests
4. indexmap used where insertion order matters
5. Hashing: SHA-256 of canonical JSON representation

---

## 14. File Ownership

| Lane | Files |
|------|-------|
| Lane 1 (Domain/IR) | src/domain/, src/ir/, schemas/ |
| Lane 2 (CLI/Storage) | src/cli.rs, src/commands/, src/storage/ |
| Lane 3 (Compiler) | src/compiler/ |
| Lane 4 (Validators) | src/validators/ |
| Lane 5 (Emitters) | src/emitters/ |
| Lane 6 (TUI) | src/tui/ |
| Lane 7 (Audit) | src/audit/ |
| Lane 8 (Self-Pack) | src/self_host/, examples/motherforge-self/ |
| Lane 9 (Tests/Docs) | tests/, README.md, AGENTS.md, CLAUDE.md, docs/ |
| Lane 10 (Integration) | Cargo.toml, final-verify.sh |

---

## 15. Self-Pack Agents

The `motherforge self-pack` command generates a pack with these agents:
1. Compiler Architect — IR, compiler passes, pack format
2. Rust Implementer — Scoped changes
3. TUI Designer — Inspectability improvements
4. Pack Verifier — Deterministic output, validation
5. Engine Adapter Engineer — Emitter improvements
6. Governance Reviewer — Permission, audit, policy gates
7. Documentation Distiller — Failure-to-rules pipeline

Self-pack must forbid: cloud features, auth, marketplace, external LLM calls, bypassing validators, mixing TUI/compiler logic, nondeterministic output.

---

## 16. Quality Gates

Before merge:
1. `cargo fmt --check` passes
2. `cargo clippy --all-targets -- -D warnings` passes
3. `cargo test` passes
4. Example packs compile
5. Example packs validate
6. Self-pack validates
7. Emitters produce expected artifacts
8. Audit ledger records actions

---

## 17. Security Model

### Threats and Mitigations

| # | Threat | Mitigation |
|---|--------|------------|
| 1 | Over-permissioned agents | SecurityValidator requires rationale for all high-risk permissions |
| 2 | Context poisoning | ContextRole classification; unknown context cannot become law |
| 3 | Prompt injection through context | TrustLevel on all context sources; admission policy |
| 4 | Silent policy bypass | Validators check emitted artifacts match spec; hash verification |
| 5 | Non-deterministic generation | DeterministicUUID, sorted collections, frozen timestamps in tests |
| 6 | Fake verification | EnterpriseValidator cross-checks all validator outputs |
| 7 | Audit gaps | Every action writes to append-only JSONL ledger |
| 8 | Engine leakage | Engine-neutral IR; emitters are pure adapters |
| 9 | Human confusion | ContextRole preserves hypothesis/residue distinction |
| 10 | Scope creep | Self-pack governance rules; validator enforcement |

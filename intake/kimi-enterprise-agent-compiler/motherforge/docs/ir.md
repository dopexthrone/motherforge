# IR Specification

## AgentSystemIR

The `AgentSystemIR` is the central intermediate representation in MotherForge. It is a fully resolved, validated, and normalized data structure representing an entire agent system.

```rust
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

## AgentSystem

Top-level system metadata.

```rust
pub struct AgentSystem {
    pub id: EntityId,
    pub name: String,
    pub purpose: String,
    pub domain: String,
    pub target_engines: Vec<EngineTarget>,
    pub risk_level: RiskLevel,
    pub authority_boundary: String,
    pub success_criteria: Vec<String>,
    pub operators: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### RiskLevel

```rust
pub enum RiskLevel {
    Low,      // Internal tools, read-only access
    Medium,   // Business operations with approval gates
    High,     // Software development, can modify systems
    Critical, // Financial, medical, infrastructure
}
```

### EngineTarget

```rust
pub enum EngineTarget {
    Codex,    // OpenAI Codex / GPT-4
    Claude,   // Anthropic Claude
    Kimi,     // Moonshot Kimi
    Cursor,   // Cursor IDE
    Generic,  // Engine-agnostic
}
```

## Agent

Individual agent definition.

```rust
pub struct Agent {
    pub id: EntityId,
    pub name: String,
    pub role: String,
    pub purpose: String,
    pub responsibilities: Vec<String>,
    pub allowed_tools: Vec<String>,
    pub forbidden_tools: Vec<String>,
    pub forbidden_actions: Vec<String>,
    pub required_inputs: Vec<String>,
    pub emitted_outputs: Vec<String>,
    pub escalation_rules: Vec<EscalationRule>,
    pub verification_requirements: Vec<String>,
    pub memory_policy: String,
    pub isolation_policy: String,
}
```

### EscalationRule

```rust
pub struct EscalationRule {
    pub condition: String,
    pub action: String,
    pub notify: Vec<String>,
}
```

## Skill

Callable agent capability.

```rust
pub struct Skill {
    pub id: EntityId,
    pub name: String,
    pub description: String,
    pub trigger: String,
    pub invocation_mode: InvocationMode,
    pub instructions: String,
    pub supporting_files: Vec<String>,
    pub scripts: Vec<String>,
    pub expected_outputs: Vec<String>,
    pub failure_modes: Vec<String>,
    pub engine_compatibility: Vec<EngineTarget>,
}
```

### InvocationMode

```rust
pub enum InvocationMode {
    Autonomous,      // Runs without human intervention
    Triggered,       // Runs when specific condition is met
    Scheduled,       // Runs on a timetable
    HumanGated,      // Requires explicit approval before running
    ReviewRequired,  // Output must be reviewed before use
}
```

## ToolPolicy

Permission specification for a tool.

```rust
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

### PermissionLevel

```rust
pub enum PermissionLevel {
    Deny,      // Explicitly forbidden
    Read,      // Read-only access
    Write,     // Write access
    Shell,     // Shell/command execution
    Network,   // Network access
    Browser,   // Browser automation
    Delete,    // Delete/remove operations
    Secret,    // Secret/key access
    Database,  // Database access
    Email,     // Email sending
    Payment,   // Payment processing
    Deploy,    // Deployment operations
}
```

## VerificationRule

Quality or security check.

```rust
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

### Severity

```rust
pub enum Severity {
    Info,     // Informational only
    Warning,  // Should fix but not blocking
    Error,    // Must fix for admission
    Critical, // Security or safety issue
}
```

### CheckType

```rust
pub enum CheckType {
    Presence,      // Field must be present
    Format,        // Must match expected format
    Determinism,   // Output must be deterministic
    Security,      // Security-related check
    Completeness,  // All required elements present
    Review,        // Human review required
    Test,          // Must have associated tests
    Lint,          // Style/convention check
    Custom,        // User-defined check
}
```

## GovernanceRule

Enterprise governance constraint.

```rust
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

### Enforcement

```rust
pub enum Enforcement {
    Advisory,   // Logged but not blocking
    Warn,       // Warning but allows proceed
    Block,      // Prevents operation
    Escalate,   // Escalates to human reviewer
}
```

## ContextSource

External knowledge source.

```rust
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

### TrustLevel

```rust
pub enum TrustLevel {
    Trusted,   // Fully trusted source
    Internal,  // Organization-internal
    External,  // Third-party source
    Untrusted, // Known untrusted
    Unknown,   // Trust not yet determined
}
```

### ContextRole

```rust
pub enum ContextRole {
    Law,          // Binding rules/constraints
    Instruction,  // How-to guidance
    Evidence,     // Supporting evidence
    Taste,        // Style/preferences
    Hypothesis,   // Assumptions to validate
    Residue,      // Historical decisions
}
```

## Lifecycle

The IR goes through these stages:

1. **Raw** — Fresh from parser, may have unresolved references
2. **Normalized** — Defaults applied, references resolved
3. **Admitted** — Passed all validation gates
4. **Compiled** — Pack manifest and integrity report generated
5. **Emitted** — Engine-specific output produced

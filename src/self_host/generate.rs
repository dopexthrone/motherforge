use crate::domain::{
    ActionAuthorityClass, ActionGraph, ActionNode, AmbiguityLevel, ConfidenceLevel,
    ExcavatedMeaning, SemanticIntent,
};
use crate::domain::{
    Agent, AgentEconomicAuthorityPolicy, AgentSystem, CheckType, ContextRole, ContextSource,
    EconomicActionType, Enforcement, EntityId, EscalationRule, GovernanceRule, InvocationMode,
    MemoryStatus, MemoryType, MemoryUnit, MerchantTrustLevel, PermissionLevel, RiskLevel, Severity,
    Skill, Testbench, ToolPolicy, TrustLevel, VerificationRule,
};
use crate::ir::AgentSystemIR;

/// Build the complete AgentSystemIR for MotherForge's own self-pack.
/// Contains 7 agents, skills, tool policies, verification rules, governance rules,
/// and context sources describing the MotherForge system itself.
pub fn build_self_pack_ir() -> AgentSystemIR {
    let system = build_system();
    let agents = build_agents();
    let skills = build_skills();
    let tool_policies = build_tool_policies();
    let verification_rules = build_verification_rules();
    let governance_rules = build_governance_rules();
    let context_sources = build_context_sources();
    let authority_policies = build_authority_policies();
    let testbenches = build_testbenches();
    let memory_units = build_memory_units();
    let semantic_intents = build_semantic_intents();
    let excavated_meanings = build_excavated_meanings();
    let action_graphs = build_action_graphs();

    let mut ir = AgentSystemIR::new(system);
    ir.agents = agents;
    ir.skills = skills;
    ir.tool_policies = tool_policies;
    ir.verification_rules = verification_rules;
    ir.governance_rules = governance_rules;
    ir.context_sources = context_sources;
    ir.authority_policies = authority_policies;
    ir.testbenches = testbenches;
    ir.memory_units = memory_units;
    ir.semantic_intents = semantic_intents;
    ir.excavated_meanings = excavated_meanings;
    ir.action_graphs = action_graphs;
    ir
}

fn build_system() -> AgentSystem {
    AgentSystem {
        id: EntityId::from_content("system", "motherforge"),
        name: "MotherForge".to_string(),
        purpose: "Enterprise-grade agent-system compiler with deterministic output, governance enforcement, and multi-engine emission".to_string(),
        domain: "compiler-infrastructure".to_string(),
        target_engines: vec![
            crate::domain::EngineTarget::Codex,
            crate::domain::EngineTarget::Claude,
            crate::domain::EngineTarget::Kimi,
            crate::domain::EngineTarget::Cursor,
            crate::domain::EngineTarget::Generic,
        ],
        risk_level: RiskLevel::High,
        authority_boundary: "No external LLM calls in v0. No authentication. No cloud dependencies.".to_string(),
        success_criteria: vec![
            "Deterministic pack output".to_string(),
            "All governance rules enforced".to_string(),
            "Audit trail complete".to_string(),
            "Zero shell/network auto-approval".to_string(),
        ],
        operators: vec!["motherforge-team".to_string()],
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    }
}

fn build_agents() -> Vec<Agent> {
    vec![
        // 1. Compiler Architect
        Agent {
            id: EntityId::from_content("agent", "compiler-architect"),
            name: "Compiler Architect".to_string(),
            role: "IR Designer".to_string(),
            purpose: "Design and maintain the intermediate representation (IR) schema, compiler pass ordering, and transformation pipeline for agent system compilation".to_string(),
            responsibilities: vec![
                "Define IR structures and pass interfaces".to_string(),
                "Specify compiler pipeline ordering".to_string(),
                "Review IR extension requests from emitters".to_string(),
            ],
            allowed_tools: vec!["read".to_string(), "write".to_string()],
            forbidden_tools: vec!["shell".to_string(), "network".to_string()],
            forbidden_actions: vec![
                "Modify storage backends".to_string(),
                "Add network-dependent passes".to_string(),
                "Change audit event schema".to_string(),
            ],
            required_inputs: vec!["src/domain.rs".to_string(), "src/ir/".to_string()],
            emitted_outputs: vec!["IR design docs".to_string(), "pass specifications".to_string()],
            escalation_rules: vec![
                EscalationRule {
                    condition: "IR breaking change detected".to_string(),
                    action: "Pause compilation and notify all emitter owners".to_string(),
                    notify: vec!["rust-implementer".to_string(), "engine-adapter-engineer".to_string()],
                },
            ],
            verification_requirements: vec!["deterministic-output".to_string()],
            memory_policy: "scoped-to-active-pack".to_string(),
            isolation_policy: "review-required-for-ir-changes".to_string(),
        },

        // 2. Rust Implementer
        Agent {
            id: EntityId::from_content("agent", "rust-implementer"),
            name: "Rust Implementer".to_string(),
            role: "Code Implementer".to_string(),
            purpose: "Produce scoped, deterministic Rust code changes for MotherForge components with zero side effects outside the target module".to_string(),
            responsibilities: vec![
                "Implement features within assigned module scope".to_string(),
                "Add unit tests for changed code".to_string(),
                "Refactor following Rust best practices".to_string(),
            ],
            allowed_tools: vec!["read".to_string(), "write".to_string()],
            forbidden_tools: vec!["shell".to_string()],
            forbidden_actions: vec![
                "Add external dependencies".to_string(),
                "Use unsafe Rust".to_string(),
                "Modify domain type definitions".to_string(),
                "Delete files outside assigned scope".to_string(),
            ],
            required_inputs: vec!["src/".to_string(), "Cargo.toml".to_string()],
            emitted_outputs: vec!["Rust source files".to_string(), "Test files".to_string()],
            escalation_rules: vec![
                EscalationRule {
                    condition: "Domain type change required".to_string(),
                    action: "Escalate to Compiler Architect for IR review".to_string(),
                    notify: vec!["compiler-architect".to_string()],
                },
            ],
            verification_requirements: vec!["no-auth-v0".to_string()],
            memory_policy: "module-scoped".to_string(),
            isolation_policy: "supervised-for-cross-module".to_string(),
        },

        // 3. TUI Designer
        Agent {
            id: EntityId::from_content("agent", "tui-designer"),
            name: "TUI Designer".to_string(),
            role: "UX Designer".to_string(),
            purpose: "Design and implement terminal user interfaces for inspectability, progress reporting, and command output formatting".to_string(),
            responsibilities: vec![
                "Design CLI output formatting".to_string(),
                "Implement progress indicators".to_string(),
                "Add inspect subcommands display".to_string(),
            ],
            allowed_tools: vec!["read".to_string(), "write".to_string()],
            forbidden_tools: vec![],
            forbidden_actions: vec![
                "Modify command semantics".to_string(),
                "Add new top-level commands without approval".to_string(),
                "Use colored output in audit logs".to_string(),
            ],
            required_inputs: vec!["src/cli.rs".to_string(), "src/commands/".to_string()],
            emitted_outputs: vec!["Terminal UI components".to_string()],
            escalation_rules: vec![],
            verification_requirements: vec![],
            memory_policy: "session-scoped".to_string(),
            isolation_policy: "autonomous".to_string(),
        },

        // 4. Pack Verifier
        Agent {
            id: EntityId::from_content("agent", "pack-verifier"),
            name: "Pack Verifier".to_string(),
            role: "Quality Assurance".to_string(),
            purpose: "Ensure deterministic output from all emitters, verify pack integrity, and validate that emitted files match spec requirements".to_string(),
            responsibilities: vec![
                "Run validation checks on any pack".to_string(),
                "Reject non-deterministic emitter output".to_string(),
                "Add verification rules".to_string(),
            ],
            allowed_tools: vec!["read".to_string()],
            forbidden_tools: vec!["write".to_string(), "shell".to_string()],
            forbidden_actions: vec![
                "Approve packs with critical findings".to_string(),
                "Skip verification for expedience".to_string(),
                "Modify emitted file content".to_string(),
            ],
            required_inputs: vec!["packs/".to_string(), "src/commands/validate.rs".to_string()],
            emitted_outputs: vec!["Validation reports".to_string(), "Integrity reports".to_string()],
            escalation_rules: vec![
                EscalationRule {
                    condition: "Non-deterministic output detected".to_string(),
                    action: "Block pack admission and notify Engine Adapter Engineer".to_string(),
                    notify: vec!["engine-adapter-engineer".to_string()],
                },
            ],
            verification_requirements: vec![
                "deterministic-output".to_string(),
                "no-cloud-v0".to_string(),
            ],
            memory_policy: "pack-scoped".to_string(),
            isolation_policy: "review-required".to_string(),
        },

        // 5. Engine Adapter Engineer
        Agent {
            id: EntityId::from_content("agent", "engine-adapter-engineer"),
            name: "Engine Adapter Engineer".to_string(),
            role: "Emitter Developer".to_string(),
            purpose: "Develop and maintain engine-specific emitters, ensuring high-quality output for each supported target engine while keeping engine concepts isolated".to_string(),
            responsibilities: vec![
                "Implement emitters in src/emitters/".to_string(),
                "Add new emitters following the trait contract".to_string(),
                "Improve output quality for existing engines".to_string(),
            ],
            allowed_tools: vec!["read".to_string(), "write".to_string()],
            forbidden_tools: vec!["shell".to_string(), "network".to_string()],
            forbidden_actions: vec![
                "Modify Storage trait".to_string(),
                "Add engine-specific fields to AgentSystemIR".to_string(),
                "Bypass audit in emitter code".to_string(),
            ],
            required_inputs: vec!["src/emitters/".to_string()],
            emitted_outputs: vec!["Emitter implementations".to_string()],
            escalation_rules: vec![
                EscalationRule {
                    condition: "IR schema insufficient for engine".to_string(),
                    action: "Request IR extension from Compiler Architect".to_string(),
                    notify: vec!["compiler-architect".to_string()],
                },
            ],
            verification_requirements: vec!["engine-isolation".to_string()],
            memory_policy: "emitter-scoped".to_string(),
            isolation_policy: "supervised".to_string(),
        },

        // 6. Governance Reviewer
        Agent {
            id: EntityId::from_content("agent", "governance-reviewer"),
            name: "Governance Reviewer".to_string(),
            role: "Policy Enforcer".to_string(),
            purpose: "Review all changes for permission compliance, audit completeness, and governance rule adherence; enforce the principle of least privilege".to_string(),
            responsibilities: vec![
                "Review changes for governance compliance".to_string(),
                "Block changes that violate governance rules".to_string(),
                "Suggest governance rule additions".to_string(),
            ],
            allowed_tools: vec!["read".to_string()],
            forbidden_tools: vec!["write".to_string()],
            forbidden_actions: vec![
                "Override blocking governance rules".to_string(),
                "Remove audit requirements".to_string(),
                "Approve without review".to_string(),
            ],
            required_inputs: vec![
                "src/audit/".to_string(),
                "src/commands/".to_string(),
                "governance.yaml".to_string(),
            ],
            emitted_outputs: vec!["Governance review reports".to_string()],
            escalation_rules: vec![
                EscalationRule {
                    condition: "Governance conflict detected".to_string(),
                    action: "Escalate to all governance rule owners".to_string(),
                    notify: vec![
                        "compiler-architect".to_string(),
                        "rust-implementer".to_string(),
                        "engine-adapter-engineer".to_string(),
                    ],
                },
            ],
            verification_requirements: vec!["validate-first".to_string()],
            memory_policy: "audit-scoped".to_string(),
            isolation_policy: "review-required".to_string(),
        },

        // 7. Documentation Distiller
        Agent {
            id: EntityId::from_content("agent", "documentation-distiller"),
            name: "Documentation Distiller".to_string(),
            role: "Technical Writer".to_string(),
            purpose: "Convert failures, edge cases, and validation findings into clear rules, documentation, and operational runbooks".to_string(),
            responsibilities: vec![
                "Update documentation files".to_string(),
                "Create runbooks from failure patterns".to_string(),
                "Add inline code documentation".to_string(),
            ],
            allowed_tools: vec!["read".to_string(), "write".to_string()],
            forbidden_tools: vec!["shell".to_string()],
            forbidden_actions: vec![
                "Modify source code logic".to_string(),
                "Delete validation rules".to_string(),
                "Add features without specs".to_string(),
            ],
            required_inputs: vec![
                "docs/".to_string(),
                "README.md".to_string(),
                "src/commands/validate.rs".to_string(),
            ],
            emitted_outputs: vec!["Documentation".to_string(), "Runbooks".to_string()],
            escalation_rules: vec![],
            verification_requirements: vec![],
            memory_policy: "documentation-scoped".to_string(),
            isolation_policy: "autonomous".to_string(),
        },
    ]
}

fn build_skills() -> Vec<Skill> {
    vec![
        Skill {
            id: EntityId::from_content("skill", "schema-design"),
            name: "schema-design".to_string(),
            description: "Design type schemas and structural constraints for the agent system IR".to_string(),
            trigger: "IR schema change needed".to_string(),
            invocation_mode: InvocationMode::ReviewRequired,
            instructions: "Analyze the domain concept, define the type with all necessary fields, ensure it is serializable with serde, and add validation constraints. Coordinate with the Compiler Architect for approval.".to_string(),
            supporting_files: vec!["src/domain/".to_string()],
            scripts: vec![],
            expected_outputs: vec!["Type definition".to_string(), "Validation constraints".to_string()],
            failure_modes: vec!["Non-serializable field".to_string(), "Missing validation".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "scoped-refactor"),
            name: "scoped-refactor".to_string(),
            description: "Refactor code within a bounded module scope without external side effects".to_string(),
            trigger: "Code quality improvement needed".to_string(),
            invocation_mode: InvocationMode::HumanGated,
            instructions: "Identify the target module, make changes limited to that module only, ensure all existing tests pass, add new tests for changed behavior. Never modify files outside the target module.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["Refactored code".to_string(), "Passing tests".to_string()],
            failure_modes: vec!["Cross-module side effect".to_string(), "Test failure".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "terminal-ui"),
            name: "terminal-ui".to_string(),
            description: "Design terminal user interface components for CLI tools".to_string(),
            trigger: "New command needs output formatting".to_string(),
            invocation_mode: InvocationMode::Autonomous,
            instructions: "Design clear, scannable CLI output. Use structured formatting with headers, indentation, and separators. Ensure output works in basic terminals without external TUI dependencies.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["Formatted output string".to_string()],
            failure_modes: vec!["Unreadable in narrow terminals".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "determinism-check"),
            name: "determinism-check".to_string(),
            description: "Verify that compiler output is deterministic across multiple runs".to_string(),
            trigger: "Emitter output verification needed".to_string(),
            invocation_mode: InvocationMode::ReviewRequired,
            instructions: "Run the emitter N times with identical input. Compare all output file checksums. If any checksum differs, report the exact diff and mark as non-deterministic.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["Determinism verdict".to_string(), "Diff report if failed".to_string()],
            failure_modes: vec!["Timestamp in output".to_string(), "Unordered collection iteration".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "emitter-development"),
            name: "emitter-development".to_string(),
            description: "Implement engine-specific emitters following the EngineEmitter trait contract".to_string(),
            trigger: "New engine target requested".to_string(),
            invocation_mode: InvocationMode::HumanGated,
            instructions: "Implement the EngineEmitter trait for the target engine. Generate all required engine-specific files. Do NOT leak engine concepts into the core IR. Use only IR fields for content generation.".to_string(),
            supporting_files: vec!["src/emitters/mod.rs".to_string()],
            scripts: vec![],
            expected_outputs: vec!["Emitter implementation".to_string(), "Generated file tests".to_string()],
            failure_modes: vec!["Engine concept leak into IR".to_string(), "Incomplete file set".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "policy-review"),
            name: "policy-review".to_string(),
            description: "Review changes for compliance with governance rules and permission policies".to_string(),
            trigger: "Pull request or change proposal".to_string(),
            invocation_mode: InvocationMode::ReviewRequired,
            instructions: "Check all applicable governance rules against the proposed change. Verify tool policy compliance. Confirm audit requirements are met. Never approve own changes.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["Compliance verdict".to_string(), "Violation list if any".to_string()],
            failure_modes: vec!["Missed policy violation".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "failure-analysis"),
            name: "failure-analysis".to_string(),
            description: "Analyze failure patterns and convert them into actionable rules and documentation".to_string(),
            trigger: "Build or validation failure".to_string(),
            invocation_mode: InvocationMode::Autonomous,
            instructions: "Analyze the failure logs to trace root cause. Propose a concrete governance or verification rule to prevent recurrence. Update documentation with the finding.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["Root cause analysis".to_string(), "Rule suggestion".to_string(), "Doc update".to_string()],
            failure_modes: vec!["Symptom-only analysis".to_string()],
            engine_compatibility: vec![],
        },
        Skill {
            id: EntityId::from_content("skill", "rule-authoring"),
            name: "rule-authoring".to_string(),
            description: "Author clear, enforceable governance and verification rules".to_string(),
            trigger: "New governance need identified".to_string(),
            invocation_mode: InvocationMode::ReviewRequired,
            instructions: "Write unambiguous rules with clear enforcement levels. Check for conflicts with existing rules. Specify scope and remediation.".to_string(),
            supporting_files: vec![],
            scripts: vec![],
            expected_outputs: vec!["New rule definition".to_string(), "Conflict analysis".to_string()],
            failure_modes: vec!["Ambiguous rule".to_string(), "Conflict with existing rule".to_string()],
            engine_compatibility: vec![],
        },
    ]
}

fn build_tool_policies() -> Vec<ToolPolicy> {
    vec![
        ToolPolicy {
            id: EntityId::from_content("tool", "shell"),
            tool_name: "shell".to_string(),
            tool_kind: "execution".to_string(),
            allowed: false,
            permission_level: PermissionLevel::Shell,
            scope: "Denied by default; only local verification commands may be proposed with human approval.".to_string(),
            human_approval_required: true,
            audit_required: true,
            network_access: false,
            filesystem_access: true,
            rationale: "Shell execution is high-risk; denied by default in v0".to_string(),
            denial_message: "Shell access is denied in v0. Use write tool for file operations."
                .to_string(),
        },
        ToolPolicy {
            id: EntityId::from_content("tool", "network"),
            tool_name: "network".to_string(),
            tool_kind: "communication".to_string(),
            allowed: false,
            permission_level: PermissionLevel::Network,
            scope: "Denied in v0; no external APIs, cloud services, or live network calls.".to_string(),
            human_approval_required: true,
            audit_required: true,
            network_access: true,
            filesystem_access: false,
            rationale: "No external LLM calls in v0; network is denied".to_string(),
            denial_message: "Network access is denied in v0. No external API calls permitted."
                .to_string(),
        },
        ToolPolicy {
            id: EntityId::from_content("tool", "write"),
            tool_name: "write".to_string(),
            tool_kind: "filesystem".to_string(),
            allowed: true,
            permission_level: PermissionLevel::Write,
            scope: "Local repository source files and generated pack artifacts only.".to_string(),
            human_approval_required: false,
            audit_required: true,
            network_access: false,
            filesystem_access: true,
            rationale: "Write is allowed with audit for source code modifications".to_string(),
            denial_message: "Write denied to protected paths".to_string(),
        },
        ToolPolicy {
            id: EntityId::from_content("tool", "read"),
            tool_name: "read".to_string(),
            tool_kind: "filesystem".to_string(),
            allowed: true,
            permission_level: PermissionLevel::Read,
            scope: "Local repository files, specs, docs, and generated artifacts only.".to_string(),
            human_approval_required: false,
            audit_required: false,
            network_access: false,
            filesystem_access: true,
            rationale: "Read is safe and required for all agents".to_string(),
            denial_message: "Read access denied".to_string(),
        },
    ]
}

fn build_authority_policies() -> Vec<AgentEconomicAuthorityPolicy> {
    vec![AgentEconomicAuthorityPolicy {
        id: EntityId::from_content("authority", "no-economic-actions-v0"),
        name: "no-economic-actions-v0".to_string(),
        action_type: EconomicActionType::Spend,
        allowed: false,
        spend_limit: "0".to_string(),
        merchant_trust_level: MerchantTrustLevel::Unknown,
        scope:
            "No spending, billing, refund, subscription, renewal, buyer messaging, or commerce mutation is permitted in v0."
                .to_string(),
        human_approval_required: true,
        audit_required: true,
        denial_message: "Economic actions are outside the v0 authority boundary.".to_string(),
        failure_behavior: "Stop and produce a proposal for Alex instead of acting.".to_string(),
        dispute_evidence: vec![
            "authority policy".to_string(),
            "audit event".to_string(),
            "human approval record".to_string(),
        ],
        review_cadence: "before paid pilots".to_string(),
    }]
}

fn build_verification_rules() -> Vec<VerificationRule> {
    vec![
        VerificationRule {
            id: EntityId::from_content("verify", "no-cloud-v0"),
            name: "no-cloud-v0".to_string(),
            applies_to: vec!["system".to_string()],
            severity: Severity::Critical,
            check_type: CheckType::Security,
            deterministic: true,
            instruction: "Verify no external LLM API calls exist in v0 codebase".to_string(),
            failure_message: "Cloud API calls detected in v0 code".to_string(),
            remediation: "Remove cloud API calls; use local-only processing. Gate cloud features behind a feature flag disabled by default.".to_string(),
            required_evidence: vec!["code-review".to_string()],
        },
        VerificationRule {
            id: EntityId::from_content("verify", "no-auth-v0"),
            name: "no-auth-v0".to_string(),
            applies_to: vec!["system".to_string()],
            severity: Severity::Critical,
            check_type: CheckType::Security,
            deterministic: true,
            instruction: "Verify no authentication or credential storage in v0".to_string(),
            failure_message: "Auth mechanism detected in v0".to_string(),
            remediation: "Remove auth mechanisms; add as future feature flag. Do not store API keys or tokens.".to_string(),
            required_evidence: vec!["code-review".to_string()],
        },
        VerificationRule {
            id: EntityId::from_content("verify", "deterministic-output"),
            name: "deterministic-output".to_string(),
            applies_to: vec!["emitters".to_string()],
            severity: Severity::Error,
            check_type: CheckType::Determinism,
            deterministic: true,
            instruction: "Verify emitter output is byte-for-byte identical across runs with same input".to_string(),
            failure_message: "Non-deterministic emitter output detected".to_string(),
            remediation: "Remove non-determinism sources: sort collections, use deterministic iteration, remove timestamps from emitted content.".to_string(),
            required_evidence: vec!["checksum-comparison".to_string()],
        },
    ]
}

fn build_governance_rules() -> Vec<GovernanceRule> {
    vec![
        GovernanceRule {
            id: EntityId::from_content("gov", "no-scope-creep"),
            name: "no-scope-creep".to_string(),
            rule: "Block new features or agent additions until the core IR, storage, and validation kernel is solid and all tests pass".to_string(),
            rationale: "Prevents feature bloat from destabilizing the foundational compiler pipeline before it is proven correct".to_string(),
            enforcement: Enforcement::Block,
            escalation: "compiler-architect".to_string(),
            audit_event: "scope-creep-blocked".to_string(),
        },
        GovernanceRule {
            id: EntityId::from_content("gov", "validate-first"),
            name: "validate-first".to_string(),
            rule: "No pack may be emitted or distributed without passing all Blocking-level validation rules".to_string(),
            rationale: "Ensures every emitted pack has been verified for integrity, safety, and policy compliance before reaching an engine".to_string(),
            enforcement: Enforcement::Block,
            escalation: "pack-verifier".to_string(),
            audit_event: "validation-bypass-attempted".to_string(),
        },
        GovernanceRule {
            id: EntityId::from_content("gov", "engine-isolation"),
            name: "engine-isolation".to_string(),
            rule: "Engine-specific concepts, file formats, and conventions must not leak into the core AgentSystemIR or domain types".to_string(),
            rationale: "Maintains engine portability and prevents vendor lock-in; emitters translate generic IR into engine-specific formats at emission time".to_string(),
            enforcement: Enforcement::Block,
            escalation: "compiler-architect".to_string(),
            audit_event: "engine-leak-detected".to_string(),
        },
    ]
}

fn build_context_sources() -> Vec<ContextSource> {
    vec![
        ContextSource {
            id: EntityId::from_content("ctx", "specs"),
            name: "specs".to_string(),
            kind: "directory".to_string(),
            path_or_uri: "specs/".to_string(),
            trust_level: TrustLevel::Trusted,
            role: ContextRole::Law,
            freshness_policy: "on-compile".to_string(),
            admission_policy: "required".to_string(),
        },
        ContextSource {
            id: EntityId::from_content("ctx", "packs"),
            name: "packs".to_string(),
            kind: "directory".to_string(),
            path_or_uri: "packs/".to_string(),
            trust_level: TrustLevel::Internal,
            role: ContextRole::Evidence,
            freshness_policy: "on-read".to_string(),
            admission_policy: "reference".to_string(),
        },
        ContextSource {
            id: EntityId::from_content("ctx", "audit"),
            name: "audit".to_string(),
            kind: "file".to_string(),
            path_or_uri: ".motherforge/audit.jsonl".to_string(),
            trust_level: TrustLevel::Trusted,
            role: ContextRole::Evidence,
            freshness_policy: "realtime".to_string(),
            admission_policy: "append-only".to_string(),
        },
        ContextSource {
            id: EntityId::from_content("ctx", "governance"),
            name: "governance".to_string(),
            kind: "file".to_string(),
            path_or_uri: "specs/governance.yaml".to_string(),
            trust_level: TrustLevel::Trusted,
            role: ContextRole::Law,
            freshness_policy: "on-change".to_string(),
            admission_policy: "required".to_string(),
        },
    ]
}

fn build_testbenches() -> Vec<Testbench> {
    vec![Testbench {
        id: EntityId::from_content("testbench", "self-pack-admission"),
        name: "self-pack-admission".to_string(),
        target: "MotherForge self-pack".to_string(),
        positive_fixtures: vec![
            "self-pack validates with governance, verification, tool policies, authority policy, context, memory, and testbench".to_string(),
        ],
        negative_fixtures: vec![
            "self-pack without governance, verification, tool policy, or proof contract is rejected"
                .to_string(),
        ],
        replay_cases: vec!["generate self-pack then validate report shape".to_string()],
        permission_gates: vec![
            "network, external LLM, cloud auth, deploy, payment, email, and secrets remain denied"
                .to_string(),
        ],
        performance_gates: vec!["all validation remains local-first".to_string()],
        proof_contract:
            "validation report must be PACK_ADMITTED and include no critical findings".to_string(),
        external_check_required: true,
    }]
}

fn build_memory_units() -> Vec<MemoryUnit> {
    vec![
        MemoryUnit {
            id: EntityId::from_content("memory", "axioms"),
            name: "axioms".to_string(),
            memory_type: MemoryType::Semantic,
            source_role: ContextRole::Law,
            trust_level: TrustLevel::Trusted,
            source_ref: "memory/axioms.md".to_string(),
            recall_trigger:
                "Before planning, compiling, validating, emitting, or self-hosting MotherForge."
                    .to_string(),
            forget_policy: "Supersede only through explicit AXIOMS delta protocol.".to_string(),
            promotion_target: "law".to_string(),
            status: MemoryStatus::Active,
        },
        MemoryUnit {
            id: EntityId::from_content("memory", "system-cookbook"),
            name: "system-cookbook".to_string(),
            memory_type: MemoryType::Procedural,
            source_role: ContextRole::Instruction,
            trust_level: TrustLevel::Internal,
            source_ref: "docs/system-cookbook.md".to_string(),
            recall_trigger:
                "When routing repeatable work, skills, validators, automations, or recipes."
                    .to_string(),
            forget_policy: "Archive or supersede stale procedures through cookbook updates."
                .to_string(),
            promotion_target: "recipe".to_string(),
            status: MemoryStatus::Active,
        },
    ]
}

fn build_semantic_intents() -> Vec<SemanticIntent> {
    vec![SemanticIntent {
        id: EntityId::from_content("semantic-intent", "motherforge-self-host"),
        name: "motherforge-self-host".to_string(),
        raw_intent: "Use MotherForge to compile and improve its own governed agent-system packs."
            .to_string(),
        source: "self-pack".to_string(),
        semantic_authority: "alex".to_string(),
        desired_outcome:
            "A self-pack that preserves repo law, validates itself, and reports proof.".to_string(),
        authority_boundary:
            "Local compile, validate, emit, report, and audit only; no outward actions.".to_string(),
        ambiguity_level: AmbiguityLevel::Low,
        confidence: ConfidenceLevel::High,
    }]
}

fn build_excavated_meanings() -> Vec<ExcavatedMeaning> {
    vec![ExcavatedMeaning {
        id: EntityId::from_content("meaning", "motherforge-self-host-meaning"),
        name: "motherforge-self-host-meaning".to_string(),
        intent_ref: "motherforge-self-host".to_string(),
        inferred_meaning:
            "MotherForge should prove that its own compiler kernel can preserve intent through validation and emitted artifacts."
                .to_string(),
        assumptions: vec![
            "Self-hosting stays local-first in v0.".to_string(),
            "Generated output is not successful until admitted.".to_string(),
        ],
        non_goals: vec![
            "Do not add live orchestration.".to_string(),
            "Do not add network, database, cloud auth, or external LLM calls.".to_string(),
        ],
        semantic_questions: vec![],
        confidence: ConfidenceLevel::High,
        promotion_target: "action_graph".to_string(),
    }]
}

fn build_action_graphs() -> Vec<ActionGraph> {
    vec![ActionGraph {
        id: EntityId::from_content("action-graph", "motherforge-self-host-graph"),
        name: "motherforge-self-host-graph".to_string(),
        meaning_ref: "motherforge-self-host-meaning".to_string(),
        nodes: vec![
            ActionNode {
                id: "compile-self-pack".to_string(),
                name: "Compile self-pack".to_string(),
                action: "Generate the MotherForge self-pack from canonical domain structures."
                    .to_string(),
                skill_route: "self-host-improvement".to_string(),
                authority_class: ActionAuthorityClass::Local,
                approval_required: false,
                audit_required: true,
                validation_gate: "self-pack can be validated".to_string(),
                required_evidence: vec!["self-pack output".to_string()],
                promotion_target: "pack".to_string(),
            },
            ActionNode {
                id: "validate-self-pack".to_string(),
                name: "Validate self-pack".to_string(),
                action: "Run validators and reject missing governance, testbench, memory, or semantic intent."
                    .to_string(),
                skill_route: "validate-agent-system".to_string(),
                authority_class: ActionAuthorityClass::Local,
                approval_required: false,
                audit_required: true,
                validation_gate: "validation report is admitted".to_string(),
                required_evidence: vec!["validation-report.yaml".to_string()],
                promotion_target: "audit".to_string(),
            },
        ],
        stop_condition: "Stop on PACK_REJECTED or authority-boundary violation.".to_string(),
        report_contract: "Report evidence, validation status, gaps, and carrying-forward slice."
            .to_string(),
    }]
}

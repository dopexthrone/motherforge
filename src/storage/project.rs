use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Locate the MotherForge workspace root by searching upward for `.motherforge/`.
/// If no marker directory is found, returns the given starting directory as the workspace.
pub fn find_workspace(start: &Path) -> Result<PathBuf> {
    let mut current = start;
    loop {
        let marker = current.join(".motherforge");
        if marker.is_dir() {
            return Ok(current.to_path_buf());
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => {
                // No marker found; use starting directory.
                return Ok(start.to_path_buf());
            }
        }
    }
}

/// Initialize a new MotherForge workspace at the given path with the given project name.
pub fn init_workspace(path: &Path, project_name: &str) -> Result<()> {
    let mf_dir = path.join(".motherforge");
    fs::create_dir_all(&mf_dir)
        .with_context(|| format!("Failed to create .motherforge at {}", path.display()))?;

    let config = mf_dir.join("config.yaml");
    let config_content = format!(
        "project: {project_name}\nversion: \"0.1.0\"\ncreated: \"{now}\"\n",
        now = chrono::Utc::now().to_rfc3339()
    );
    fs::write(&config, config_content)
        .with_context(|| format!("Failed to write config to {}", config.display()))?;

    let packs_dir = path.join("packs");
    fs::create_dir_all(&packs_dir)
        .with_context(|| format!("Failed to create packs dir at {}", packs_dir.display()))?;

    let specs_dir = path.join("specs");
    fs::create_dir_all(&specs_dir)
        .with_context(|| format!("Failed to create specs dir at {}", specs_dir.display()))?;

    // Ensure audit ledger file exists
    let audit_file = mf_dir.join("audit.jsonl");
    if !audit_file.exists() {
        fs::write(&audit_file, "")
            .with_context(|| format!("Failed to create audit file: {}", audit_file.display()))?;
    }

    println!("Workspace initialized: {}", path.display());
    println!("Project: {project_name}");
    Ok(())
}

/// Create the standard directory structure for a new pack under `specs/<name>/`.
pub fn create_pack_scaffold(workspace: &Path, name: &str) -> Result<()> {
    let pack_dir = workspace.join("specs").join(name);
    if pack_dir.exists() {
        bail!("Pack '{name}' already exists at {}", pack_dir.display());
    }

    fs::create_dir_all(&pack_dir)
        .with_context(|| format!("Failed to create pack dir: {}", pack_dir.display()))?;

    // Write a governed seed pack instead of an empty placeholder. A new pack
    // should be immediately compilable and meaningful under the validator law.
    let system_yaml = pack_dir.join("system.yaml");
    fs::write(
        &system_yaml,
        format!(
            r#"id: "{name}-system"
name: "{name}"
purpose: "Compile messy intent into a validated agent-system pack for {name}."
domain: "agent_system_compiler"
target_engines: ["codex", "claude", "generic"]
risk_level: "low"
authority_boundary: "Local-first compile, validate, emit, and audit only. No network, deployment, payment, email, secrets, or production changes."
success_criteria:
  - "Generated pack contains manifest, handoff files, tool policy, governance rules, verification rules, integrity report, and audit event."
  - "Validation reports PACK_ADMITTED before the pack is used by an executor."
operators:
  - "alex"
"#,
        ),
    )
    .with_context(|| format!("Failed to write system.yaml to {}", system_yaml.display()))?;

    let agents_yaml = pack_dir.join("agents.yaml");
    fs::write(
        &agents_yaml,
        r#"agents:
  - name: "compiler-operator"
    role: "implementation_engine"
    purpose: "Compile the system specification into deterministic runtime artifacts."
    responsibilities:
      - "Read law, specs, context, tools, governance, and verification rules before acting."
      - "Compile only the smallest validated vertical slice."
      - "Write integrity evidence and audit events for every admitted pack."
    allowed_tools:
      - "filesystem_read"
      - "filesystem_write"
      - "shell"
    forbidden_tools:
      - "network"
      - "email"
      - "payment"
      - "deploy"
      - "secrets"
    forbidden_actions:
      - "Do not access secrets."
      - "Do not deploy."
      - "Do not send email or outreach."
      - "Do not spend money or modify billing."
      - "Do not call external LLM APIs."
      - "Do not claim success without validation evidence."
    required_inputs:
      - "system.yaml"
      - "agents.yaml"
      - "tools.yaml"
      - "verification.yaml"
      - "governance.yaml"
      - "context.yaml"
      - "testbench.yaml"
      - "memory.yaml"
      - "intent.yaml"
      - "proposals.yaml"
    emitted_outputs:
      - "manifest.yaml"
      - "AGENTS.md"
      - "CLAUDE.md"
      - "integrity-report.yaml"
      - "validation-report.yaml"
      - "audit event"
    escalation_rules:
      - condition: "Validator returns PACK_REJECTED or a high-risk action is requested."
        action: "Stop and request human approval with remediation evidence."
        notify:
          - "alex"
    verification_requirements:
      - "cargo fmt --check"
      - "cargo clippy --all-targets -- -D warnings"
      - "cargo test"
      - "motherforge validate <pack>"
    memory_policy: "Use only classified context sources from the pack."
    isolation_policy: "workspace_sandbox"
"#,
    )
    .with_context(|| format!("Failed to write agents.yaml to {}", agents_yaml.display()))?;

    let skills_yaml = pack_dir.join("skills.yaml");
    fs::write(
        &skills_yaml,
        r#"skills:
  - name: "compile-agent-system"
    description: "Compile structured system intent into deterministic runtime pack artifacts."
    trigger: "When the task asks to compile, emit, validate, or hand off an agentic system."
    invocation_mode: "human_gated"
    instructions: "Preserve law, context roles, permissions, verification rules, and governance rules. Do not mutate source specs during compile."
    expected_outputs:
      - "deterministic generated artifacts"
      - "integrity report"
      - "validation report"
      - "audit event"
    failure_modes:
      - "Engine-specific concepts leak into core semantics."
      - "Generated output is treated as admitted without validation."
    engine_compatibility:
      - "codex"
      - "claude"
      - "generic"
"#,
    )
    .with_context(|| format!("Failed to write skills.yaml to {}", skills_yaml.display()))?;

    let tools_yaml = pack_dir.join("tools.yaml");
    fs::write(
        &tools_yaml,
        r#"tool_policies:
  - tool_name: "filesystem_read"
    tool_kind: "local_filesystem"
    allowed: true
    permission_level: "read"
    scope: "Read specs, docs, generated pack artifacts, and audit reports inside the local workspace."
    human_approval_required: false
    audit_required: true
    network_access: false
    filesystem_access: true
    rationale: "Required to inspect local specs, docs, and generated artifacts."
    denial_message: "Filesystem read is unavailable, so the pack cannot be compiled safely."
  - tool_name: "filesystem_write"
    tool_kind: "local_filesystem"
    allowed: true
    permission_level: "write"
    scope: "Write generated artifacts and reports only under packs/<pack>/ inside the local workspace."
    human_approval_required: true
    audit_required: true
    network_access: false
    filesystem_access: true
    rationale: "Required to write generated pack artifacts inside the local workspace."
    denial_message: "Filesystem write requires approval and audit evidence."
  - tool_name: "shell"
    tool_kind: "local_process"
    allowed: true
    permission_level: "shell"
    scope: "Run local verification commands only: cargo fmt --check, cargo clippy, cargo test, and motherforge validation commands."
    human_approval_required: true
    audit_required: true
    network_access: false
    filesystem_access: true
    rationale: "Required to run local verification commands only."
    denial_message: "Shell access requires approval and must be limited to local validation commands."
  - tool_name: "network"
    tool_kind: "external_io"
    allowed: false
    permission_level: "network"
    scope: "No network access is permitted in v0 pack compilation."
    human_approval_required: true
    audit_required: true
    network_access: false
    filesystem_access: false
    rationale: "Network is forbidden in v0 pack compilation."
    denial_message: "Network access is outside the v0 authority boundary."
"#,
    )
        .with_context(|| format!("Failed to write tools.yaml to {}", tools_yaml.display()))?;

    let authority_yaml = pack_dir.join("authority.yaml");
    fs::write(
        &authority_yaml,
        r#"authority_policies:
  - name: "no-economic-actions-v0"
    action_type: "spend"
    allowed: false
    spend_limit: "0"
    merchant_trust_level: "unknown"
    scope: "No spending, billing, refund, subscription, renewal, buyer messaging, or commerce mutation is permitted in v0."
    human_approval_required: true
    audit_required: true
    denial_message: "Economic actions are outside the v0 authority boundary."
    failure_behavior: "Stop and produce a proposal for Alex instead of acting."
    dispute_evidence:
      - "authority policy"
      - "audit event"
      - "human approval record"
    review_cadence: "before paid pilots"
"#,
    )
    .with_context(|| format!("Failed to write authority.yaml to {}", authority_yaml.display()))?;

    let verification_yaml = pack_dir.join("verification.yaml");
    fs::write(
        &verification_yaml,
        r#"verification_rules:
  - name: "required-pack-artifacts"
    applies_to:
      - "packs/<name>/manifest.yaml"
      - "packs/<name>/AGENTS.md"
      - "packs/<name>/CLAUDE.md"
      - "packs/<name>/integrity-report.yaml"
      - "packs/<name>/validation-report.yaml"
    severity: "error"
    check_type: "presence"
    deterministic: true
    instruction: "Verify every required generated artifact exists before admission."
    failure_message: "Generated pack is incomplete."
    remediation: "Re-run compile and emit, then validate again."
    required_evidence:
      - "file existence checks"
      - "validation-report.yaml"
  - name: "deterministic-output"
    applies_to:
      - "generated artifacts"
    severity: "error"
    check_type: "determinism"
    deterministic: true
    instruction: "Repeated compiles from the same frozen input must produce the same semantic artifacts."
    failure_message: "Generated output changed without input change."
    remediation: "Sort collections and remove ambient time from deterministic artifact bodies."
    required_evidence:
      - "repeat compile comparison"
"#,
    )
    .with_context(|| {
        format!(
            "Failed to write verification.yaml to {}",
            verification_yaml.display()
        )
    })?;

    let governance_yaml = pack_dir.join("governance.yaml");
    fs::write(
        &governance_yaml,
        r#"governance_rules:
  - name: "admission-not-generation"
    rule: "Generated artifacts must not be used by an executor until validation admits the pack."
    rationale: "Generation is not success; admission is success."
    enforcement: "block"
    escalation: "Stop, write remediation evidence, and ask Alex for approval before executor handoff."
    audit_event: "pack_admission_gate"
  - name: "no-outward-actions"
    rule: "No publish, email, payment, deploy, network, billing, DNS, or production action may run without explicit human approval."
    rationale: "The v0 compiler is a local-first governed build room, not an autonomous live operator."
    enforcement: "block"
    escalation: "Stop and produce a draft or proposal instead of acting."
    audit_event: "outward_action_blocked"
"#,
    )
    .with_context(|| {
        format!(
            "Failed to write governance.yaml to {}",
            governance_yaml.display()
        )
    })?;

    let context_yaml = pack_dir.join("context.yaml");
    fs::write(
        &context_yaml,
        r#"context_sources:
  - name: "repository-law"
    kind: "file"
    path_or_uri: "AGENTS.md"
    trust_level: "trusted"
    role: "law"
    freshness_policy: "Read before every compile or validation task."
    admission_policy: "May constrain output, but cannot be modified by generated artifacts."
  - name: "human-intent"
    kind: "prompt"
    path_or_uri: "KIMI_HANDOFF.md"
    trust_level: "internal"
    role: "instruction"
    freshness_policy: "Use the latest explicit handoff for the current task."
    admission_policy: "Compile into specs only after preserving constraints and unknowns."
"#,
    )
    .with_context(|| format!("Failed to write context.yaml to {}", context_yaml.display()))?;

    let testbench_yaml = pack_dir.join("testbench.yaml");
    fs::write(
        &testbench_yaml,
        r#"testbenches:
  - name: "admission-testbench"
    target: "pack admission"
    positive_fixtures:
      - "governed pack with agents, governance, verification, tool policy, authority policy, context, memory, and testbench is admitted"
    negative_fixtures:
      - "pack missing governance, verification, tool policy, memory classification, or proof contract is rejected"
    replay_cases:
      - "compile then validate the same pack twice and compare semantic report fields"
    permission_gates:
      - "high-risk tools require rationale, scope, human approval, audit, and denial message"
    performance_gates:
      - "local validation completes without network, database, or external LLM calls"
    proof_contract: "validation-report.yaml must contain PACK_ADMITTED, counts for core surfaces, and no critical findings"
    external_check_required: true
"#,
    )
    .with_context(|| {
        format!(
            "Failed to write testbench.yaml to {}",
            testbench_yaml.display()
        )
    })?;

    let memory_yaml = pack_dir.join("memory.yaml");
    fs::write(
        &memory_yaml,
        r#"memory_units:
  - name: "repository-law"
    memory_type: "semantic"
    source_role: "law"
    trust_level: "trusted"
    source_ref: "AGENTS.md"
    recall_trigger: "Before compiling, validating, emitting, or changing an agent-system pack."
    forget_policy: "Supersede only through explicit repository law update."
    promotion_target: "law"
    status: "active"
  - name: "system-cookbook"
    memory_type: "procedural"
    source_role: "instruction"
    trust_level: "internal"
    source_ref: "docs/system-cookbook.md"
    recall_trigger: "When choosing a repeatable workflow, skill, automation, validator, or recipe."
    forget_policy: "Archive or supersede stale recipes through a cookbook update."
    promotion_target: "recipe"
    status: "active"
"#,
    )
    .with_context(|| format!("Failed to write memory.yaml to {}", memory_yaml.display()))?;

    let intent_yaml = pack_dir.join("intent.yaml");
    fs::write(
        &intent_yaml,
        r#"semantic_intents:
  - name: "founder-level-intent"
    raw_intent: "Compile vague human intent into a governed agent-system pack without forcing the human to write technical specs."
    source: "workspace"
    semantic_authority: "alex"
    desired_outcome: "A validated pack that preserves intent, routes work, and reports proof."
    authority_boundary: "Local compile, validate, emit, report, and audit only. No public, production, payment, email, secrets, DNS, deployment, or outreach action."
    ambiguity_level: "medium"
    confidence: "high"
excavated_meanings:
  - name: "intent-to-governed-work"
    intent_ref: "founder-level-intent"
    inferred_meaning: "The human supplies semantic direction; MotherForge turns it into structured work with gates, evidence, and promotion targets."
    assumptions:
      - "Technical implementation details should be inferred from repo law and validators."
      - "Outward actions remain approval-gated."
    non_goals:
      - "Do not ask the human for low-level library or schema choices."
      - "Do not execute live business or production actions."
    semantic_questions: []
    confidence: "high"
    promotion_target: "action_graph"
action_graphs:
  - name: "semantic-intent-to-pack"
    meaning_ref: "intent-to-governed-work"
    nodes:
      - id: "classify-intent"
        name: "Classify intent"
        action: "Classify raw intent into role, desired outcome, ambiguity, authority boundary, and promotion target."
        skill_route: "compile-intent"
        authority_class: "local"
        approval_required: false
        audit_required: true
        validation_gate: "semantic intent has desired outcome and authority boundary"
        required_evidence:
          - "intent.yaml"
          - "validation-report.yaml"
        promotion_target: "memory_unit"
      - id: "compile-testbench"
        name: "Compile testbench"
        action: "Turn desired outcome into positive fixtures, negative fixtures, replay cases, and proof contract."
        skill_route: "agentic-testbench-compilation"
        authority_class: "local"
        approval_required: false
        audit_required: true
        validation_gate: "testbench rejects self-judged success"
        required_evidence:
          - "testbench.yaml"
          - "validation-report.yaml"
        promotion_target: "validator_backlog"
      - id: "report-to-authority"
        name: "Report to semantic authority"
        action: "Return compact proof, blockers, risks, and carrying-forward slice."
        skill_route: "ambient-build-loop"
        authority_class: "local"
        approval_required: false
        audit_required: true
        validation_gate: "report names evidence and remaining gaps"
        required_evidence:
          - "validation-report.yaml"
          - "audit event"
        promotion_target: "report"
    stop_condition: "Stop if validation fails, authority boundary is exceeded, or source truth is contradictory."
    report_contract: "Return changed files, commands run, validation status, gaps, and carrying-forward slice."
"#,
    )
    .with_context(|| format!("Failed to write intent.yaml to {}", intent_yaml.display()))?;

    let proposals_yaml = pack_dir.join("proposals.yaml");
    fs::write(
        &proposals_yaml,
        r#"structural_edges:
  - name: "proposal-engine-required"
    source_ref: "docs/system-cookbook.md"
    source_role: "evidence"
    trust_level: "internal"
    edge_type: "workflow"
    observed_pattern: "New structures can surface from failures, reports, chat residue, and automation outputs."
    proposed_structure: "Capture structural edges and route them through proposal, decision, promotion, validation, and audit."
    affected_system: "motherforge"
    risk_level: "low"
    value: "prevents momentum loss and ungoverned scope growth"
    evidence:
      - "docs/system-cookbook.md"
      - "docs/intent-compiler.md"
    status: "proposed"
structure_proposals:
  - name: "structure-proposal-engine"
    edge_ref: "proposal-engine-required"
    proposal: "Record structural edges, decide accept/deny/defer, and promote accepted structure into validated artifacts."
    rationale: "MotherForge needs a local-first way to preserve emerging structure without treating every idea as law."
    status: "accepted"
    promotion_target: "schema"
    validation_gate: "Schema and validators include structural edge proposal lifecycle types."
    required_evidence:
      - "schema output"
      - "validation report"
    approval_required: false
    denial_reason: null
    recompile_required: true
promotion_decisions:
  - name: "accept-structure-proposal-engine"
    proposal_ref: "structure-proposal-engine"
    status: "accepted"
    decided_by: "repository-law"
    reason: "Repeated system observations must become admitted structure or explicit denials."
    audit_required: true
    evidence:
      - "AGENTS.md"
      - "docs/system-cookbook.md"
promotion_events:
  - name: "promote-structure-proposal-engine"
    proposal_ref: "structure-proposal-engine"
    promoted_artifact: "proposals.yaml"
    validation_report_ref: "packs/<pack>/validation-report.yaml"
    audit_event_ref: ".motherforge/audit.jsonl"
    recompile_required: true
    evidence:
      - "proposals.yaml"
      - "validation-report.yaml"
"#,
    )
    .with_context(|| {
        format!(
            "Failed to write proposals.yaml to {}",
            proposals_yaml.display()
        )
    })?;

    println!("Created pack scaffold: specs/{name}/");
    println!("  - system.yaml");
    println!("  - agents.yaml");
    println!("  - skills.yaml");
    println!("  - tools.yaml");
    println!("  - authority.yaml");
    println!("  - verification.yaml");
    println!("  - governance.yaml");
    println!("  - context.yaml");
    println!("  - testbench.yaml");
    println!("  - memory.yaml");
    println!("  - intent.yaml");
    println!("  - proposals.yaml");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_workspace_finds_marker() {
        let temp = std::env::temp_dir().join(format!("mf-ws-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join(".motherforge")).unwrap();

        let found = find_workspace(&temp).unwrap();
        assert_eq!(found, temp);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn test_find_workspace_fallback() {
        let temp = std::env::temp_dir().join(format!("mf-fallback-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();

        let found = find_workspace(&temp).unwrap();
        assert_eq!(found, temp);

        let _ = fs::remove_dir_all(&temp);
    }
}

use super::agent_system::EngineTarget;
use super::ids::EntityId;
use super::verification::Severity;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A compiled pack — the output of the MotherForge compiler.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Pack {
    #[serde(default)]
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

/// A single file generated during compilation.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GeneratedFile {
    pub path: String,
    pub content_hash: String,
    pub description: String,
}

/// Manifest describing the pack contents.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PackManifest {
    pub pack_id: String,
    pub system_name: String,
    pub version: String,
    pub created_at: DateTime<Utc>,
    pub target_engines: Vec<EngineTarget>,
    pub files: Vec<String>,
}

/// Overall integrity status of a pack.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IntegrityStatus {
    #[default]
    Pending,
    Pass,
    Fail,
    Warn,
}

/// A single integrity finding.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Finding {
    pub path: String,
    pub problem: String,
    pub severity: Severity,
    pub remediation: String,
}

/// Integrity report for a compiled pack.
#[derive(Default, Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct IntegrityReport {
    pub status: IntegrityStatus,
    pub checks_passed: u32,
    pub checks_failed: u32,
    pub checks_warned: u32,
    pub input_hash: String,
    pub output_hash: String,
    pub findings: Vec<Finding>,
}

/// Overall validation status for a pack.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    #[default]
    Pending,
    Admitted,
    Rejected,
    AdmittedWithWarnings,
}

/// A single validation finding from a validator pass.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ValidationFinding {
    pub path: String,
    pub problem: String,
    pub severity: Severity,
    pub remediation: String,
}

/// Summary statistics for a validation run.
#[derive(Default, Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ValidationSummary {
    pub total_checks: u32,
    pub passed: u32,
    pub failed: u32,
    pub warnings: u32,
    pub missing: u32,
}

/// Complete validation report produced by running all validators.
#[derive(Default, Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ValidationReport {
    pub pack_name: String,
    pub validated_at: DateTime<Utc>,
    pub overall_status: ValidationStatus,
    pub findings: Vec<ValidationFinding>,
    pub summary: ValidationSummary,
}

/// Machine-readable report produced by the compile command.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CompileReport {
    pub schema_version: String,
    pub pack_name: String,
    pub state: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub agent_count: usize,
    pub skill_count: usize,
    pub tool_policy_count: usize,
    pub authority_policy_count: usize,
    pub testbench_count: usize,
    pub memory_unit_count: usize,
    pub semantic_intent_count: usize,
    pub excavated_meaning_count: usize,
    pub action_graph_count: usize,
    pub structural_edge_count: usize,
    pub structure_proposal_count: usize,
    pub promotion_decision_count: usize,
    pub promotion_event_count: usize,
    pub verification_rule_count: usize,
    pub governance_rule_count: usize,
    pub warnings: Vec<String>,
    pub approval_required: bool,
    pub evidence: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// Machine-readable report produced by the emit command.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EmissionReport {
    pub schema_version: String,
    pub pack_name: String,
    pub engine: String,
    pub state: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub emitted_files: Vec<String>,
    pub preserved_governance_rules: usize,
    pub preserved_verification_rules: usize,
    pub preserved_tool_policies: usize,
    pub preserved_authority_policies: usize,
    pub preserved_context_sources: usize,
    pub approval_required: bool,
    pub evidence: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// Machine-readable report produced by the audit command.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AuditQueryReport {
    pub schema_version: String,
    pub pack_name: String,
    pub state: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub event_count: usize,
    pub events: Vec<crate::domain::AuditEvent>,
    pub approval_required: bool,
    pub evidence: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// A single concrete next action that another agent can execute or inspect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NextAction {
    pub id: String,
    pub title: String,
    pub command: String,
    pub rationale: String,
    pub expected_evidence: Vec<String>,
}

/// Headless continuation report for agent-native operation.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NextActionReport {
    pub schema_version: String,
    pub pack_name: String,
    pub state: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub findings: Vec<ValidationFinding>,
    pub approval_required: bool,
    pub next_action: NextAction,
    pub evidence: Vec<String>,
    pub stop_condition: String,
    pub created_at: DateTime<Utc>,
}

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

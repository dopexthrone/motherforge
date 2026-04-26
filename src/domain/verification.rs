use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Severity of a verification finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

/// The kind of check a verification rule performs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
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

/// A rule that defines how something should be verified.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct VerificationRule {
    #[serde(default)]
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

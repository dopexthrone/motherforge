use super::ids::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

fn now() -> DateTime<Utc> {
    Utc::now()
}

/// Classification of the agent system's operational risk.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Default,
    Hash,
    Ord,
    PartialOrd,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    #[default]
    Low,
    Medium,
    High,
    Critical,
}

/// Target AI engine for code generation.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash, Ord, PartialOrd, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EngineTarget {
    Codex,
    Claude,
    Kimi,
    Cursor,
    Generic,
}

/// The top-level agent system specification.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AgentSystem {
    #[serde(default)]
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
    pub created_at: DateTime<Utc>,
    #[serde(default = "now")]
    pub updated_at: DateTime<Utc>,
}

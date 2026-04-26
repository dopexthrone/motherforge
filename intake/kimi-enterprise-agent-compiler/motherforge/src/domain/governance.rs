use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Enforcement action when a governance rule is violated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Enforcement {
    Advisory,
    Warn,
    Block,
    Escalate,
}

/// A governance rule constraining system behavior.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GovernanceRule {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub rule: String,
    pub rationale: String,
    pub enforcement: Enforcement,
    pub escalation: String,
    pub audit_event: String,
}

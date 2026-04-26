use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Escalation triggered when an agent hits a boundary condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EscalationRule {
    pub condition: String,
    pub action: String,
    pub notify: Vec<String>,
}

/// A single agent definition within the system.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Agent {
    #[serde(default)]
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

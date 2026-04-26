use super::context::{ContextRole, TrustLevel};
use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// The cognitive role a remembered artifact plays in an agent system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    Working,
    Episodic,
    Semantic,
    Procedural,
    Entity,
}

/// Lifecycle state for memory. MotherForge forgets by demotion/supersession,
/// not by destructive deletion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Active,
    Review,
    Superseded,
    Archived,
    Rejected,
}

/// A classified memory artifact that can be recalled, forgotten, or promoted.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MemoryUnit {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub memory_type: MemoryType,
    pub source_role: ContextRole,
    pub trust_level: TrustLevel,
    pub source_ref: String,
    pub recall_trigger: String,
    pub forget_policy: String,
    pub promotion_target: String,
    pub status: MemoryStatus,
}

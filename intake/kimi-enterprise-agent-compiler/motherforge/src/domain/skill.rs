use super::agent_system::EngineTarget;
use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// How a skill may be invoked at runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InvocationMode {
    Autonomous,
    Triggered,
    Scheduled,
    HumanGated,
    ReviewRequired,
}

/// A reusable capability assigned to one or more agents.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Skill {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub description: String,
    pub trigger: String,
    pub invocation_mode: InvocationMode,
    pub instructions: String,
    #[serde(default)]
    pub supporting_files: Vec<String>,
    #[serde(default)]
    pub scripts: Vec<String>,
    pub expected_outputs: Vec<String>,
    #[serde(default)]
    pub failure_modes: Vec<String>,
    #[serde(default)]
    pub engine_compatibility: Vec<EngineTarget>,
}

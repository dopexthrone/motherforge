use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Executable pressure that proves an agent system cannot satisfy intent by self-report alone.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Testbench {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub target: String,
    pub positive_fixtures: Vec<String>,
    pub negative_fixtures: Vec<String>,
    pub replay_cases: Vec<String>,
    pub permission_gates: Vec<String>,
    pub performance_gates: Vec<String>,
    pub proof_contract: String,
    pub external_check_required: bool,
}

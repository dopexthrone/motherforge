use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GraphHealthState {
    Green,
    Yellow,
    Red,
    Blue,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HealthSignal {
    pub state: GraphHealthState,
    pub label: String,
    pub detail: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub layer: String,
    pub health: GraphHealthState,
    pub health_reason: String,
    pub summary: String,
    pub evidence: Vec<String>,
    pub risks: Vec<String>,
    pub gates: Vec<String>,
    pub recommendation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub edge_type: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BuildSurfaceRecommendation {
    pub id: String,
    pub priority: usize,
    pub state: GraphHealthState,
    pub title: String,
    pub reason: String,
    pub target_node: String,
    pub owner_agent: String,
    pub command: String,
    pub required_proof: String,
    pub promotion_target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GraphGauge {
    pub name: String,
    pub value: usize,
    pub state: GraphHealthState,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SystemGraph {
    pub schema_version: String,
    pub generated_at: DateTime<Utc>,
    pub workspace: String,
    pub overall_health: GraphHealthState,
    pub pack_count: usize,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub health_signals: Vec<HealthSignal>,
    pub gauges: Vec<GraphGauge>,
    pub recommendations: Vec<BuildSurfaceRecommendation>,
}

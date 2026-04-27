use super::ids::EntityId;
use serde::{Deserialize, Serialize};

/// Confidence used when turning compressed human intent into lower-level work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    Low,
    Medium,
    High,
}

/// Ambiguity remaining in a semantic intent after excavation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AmbiguityLevel {
    Low,
    Medium,
    High,
}

/// Authority class for an action graph node. High-risk classes require approval
/// and audit before they can ever become executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionAuthorityClass {
    Local,
    Write,
    Shell,
    Network,
    Browser,
    Database,
    Secrets,
    Email,
    Payment,
    Deploy,
    Production,
    Public,
}

impl ActionAuthorityClass {
    pub fn is_high_risk(&self) -> bool {
        !matches!(self, ActionAuthorityClass::Local)
    }
}

/// Human-level compressed intent. This is the interface Alex should be able to
/// use without writing technical task specs.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SemanticIntent {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub raw_intent: String,
    pub source: String,
    pub semantic_authority: String,
    pub desired_outcome: String,
    pub authority_boundary: String,
    pub ambiguity_level: AmbiguityLevel,
    pub confidence: ConfidenceLevel,
}

/// The compiler's best explicit reading of a semantic intent.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExcavatedMeaning {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub intent_ref: String,
    pub inferred_meaning: String,
    pub assumptions: Vec<String>,
    pub non_goals: Vec<String>,
    pub semantic_questions: Vec<String>,
    pub confidence: ConfidenceLevel,
    pub promotion_target: String,
}

/// One executable or inspectable action inside an action graph.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActionNode {
    pub id: String,
    pub name: String,
    pub action: String,
    pub skill_route: String,
    pub authority_class: ActionAuthorityClass,
    pub approval_required: bool,
    pub audit_required: bool,
    pub validation_gate: String,
    pub required_evidence: Vec<String>,
    pub promotion_target: String,
}

/// A routed work graph produced from excavated meaning.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActionGraph {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub meaning_ref: String,
    pub nodes: Vec<ActionNode>,
    pub stop_condition: String,
    pub report_contract: String,
}

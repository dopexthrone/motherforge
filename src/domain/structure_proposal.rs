use super::{ContextRole, RiskLevel, TrustLevel};
use crate::domain::ids::EntityId;
use serde::{Deserialize, Serialize};

/// The kind of structure implied by an observation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StructuralEdgeType {
    Skill,
    Tool,
    Memory,
    Agent,
    Validator,
    Emitter,
    Report,
    Workflow,
    Permission,
    Schema,
    Automation,
    Decision,
}

/// Lifecycle state for a structural edge or proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Proposed,
    Accepted,
    Denied,
    Deferred,
    Promoted,
    Superseded,
}

impl ProposalStatus {
    pub fn requires_promotion_evidence(&self) -> bool {
        matches!(self, ProposalStatus::Accepted | ProposalStatus::Promoted)
    }

    pub fn requires_denial_reason(&self) -> bool {
        matches!(self, ProposalStatus::Denied)
    }
}

/// A candidate structural implication surfaced from intent, reports, failures,
/// validators, or automation residue.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StructuralEdge {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub source_ref: String,
    pub source_role: ContextRole,
    pub trust_level: TrustLevel,
    pub edge_type: StructuralEdgeType,
    pub observed_pattern: String,
    pub proposed_structure: String,
    pub affected_system: String,
    pub risk_level: RiskLevel,
    pub value: String,
    pub evidence: Vec<String>,
    pub status: ProposalStatus,
}

/// A concrete proposal created from a structural edge.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StructureProposal {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub edge_ref: String,
    pub proposal: String,
    pub rationale: String,
    pub status: ProposalStatus,
    pub promotion_target: String,
    pub validation_gate: String,
    pub required_evidence: Vec<String>,
    pub approval_required: bool,
    #[serde(default)]
    pub denial_reason: Option<String>,
    pub recompile_required: bool,
}

/// The explicit accept/deny/defer decision for a structure proposal.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PromotionDecision {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub proposal_ref: String,
    pub status: ProposalStatus,
    pub decided_by: String,
    pub reason: String,
    pub audit_required: bool,
    pub evidence: Vec<String>,
}

/// Evidence that an accepted proposal became a real system artifact.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PromotionEvent {
    #[serde(default)]
    pub id: EntityId,
    pub name: String,
    pub proposal_ref: String,
    pub promoted_artifact: String,
    pub validation_report_ref: String,
    pub audit_event_ref: String,
    pub recompile_required: bool,
    pub evidence: Vec<String>,
}

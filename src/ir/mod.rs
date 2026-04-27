//! Intermediate Representation (IR) layer.
//!
//! The IR is the validated, normalized, and resolved form of an AgentSystem
//! after parsing from YAML. All downstream phases (validators, compiler)
//! operate exclusively on the IR.

use crate::domain::*;

/// The fully parsed, normalized, and resolved intermediate representation.
#[derive(Debug, Clone)]
pub struct AgentSystemIR {
    pub system: AgentSystem,
    pub agents: Vec<Agent>,
    pub skills: Vec<Skill>,
    pub tool_policies: Vec<ToolPolicy>,
    pub verification_rules: Vec<VerificationRule>,
    pub governance_rules: Vec<GovernanceRule>,
    pub context_sources: Vec<ContextSource>,
    pub authority_policies: Vec<AgentEconomicAuthorityPolicy>,
    pub testbenches: Vec<Testbench>,
    pub memory_units: Vec<MemoryUnit>,
    pub semantic_intents: Vec<SemanticIntent>,
    pub excavated_meanings: Vec<ExcavatedMeaning>,
    pub action_graphs: Vec<ActionGraph>,
    pub structural_edges: Vec<StructuralEdge>,
    pub structure_proposals: Vec<StructureProposal>,
    pub promotion_decisions: Vec<PromotionDecision>,
    pub promotion_events: Vec<PromotionEvent>,
    pub raw: Option<serde_yaml::Value>,
}

impl AgentSystemIR {
    /// Create a new IR from a parsed system.
    pub fn new(system: AgentSystem) -> Self {
        AgentSystemIR {
            system,
            agents: Vec::new(),
            skills: Vec::new(),
            tool_policies: Vec::new(),
            verification_rules: Vec::new(),
            governance_rules: Vec::new(),
            context_sources: Vec::new(),
            authority_policies: Vec::new(),
            testbenches: Vec::new(),
            memory_units: Vec::new(),
            semantic_intents: Vec::new(),
            excavated_meanings: Vec::new(),
            action_graphs: Vec::new(),
            structural_edges: Vec::new(),
            structure_proposals: Vec::new(),
            promotion_decisions: Vec::new(),
            promotion_events: Vec::new(),
            raw: None,
        }
    }
}

pub mod admission;
pub mod normalizer;
pub mod parser;
pub mod resolver;

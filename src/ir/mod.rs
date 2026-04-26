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
            raw: None,
        }
    }
}

pub mod admission;
pub mod normalizer;
pub mod parser;
pub mod resolver;

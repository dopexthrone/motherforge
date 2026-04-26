//! IR admission checks — gatekeeper before validation.
//!
//! These are structural sanity checks that run before the full
//! validator suite. If admission fails, the IR is rejected outright.

use crate::domain::RiskLevel;
use crate::ir::AgentSystemIR;

/// Admission decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionDecision {
    Admit,
    Reject(Vec<String>),
}

/// Run admission checks against the IR.
pub fn check(ir: &AgentSystemIR) -> AdmissionDecision {
    let mut reasons = Vec::new();

    // 1. System must have a name
    if ir.system.name.trim().is_empty() {
        reasons.push("system.name is empty".into());
    }

    // 2. System must have a purpose
    if ir.system.purpose.trim().is_empty() {
        reasons.push("system.purpose is empty".into());
    }

    // 3. Must have at least one target engine
    if ir.system.target_engines.is_empty() {
        reasons.push("system.target_engines is empty".into());
    }

    // 4. High/Critical risk must have operators
    if matches!(ir.system.risk_level, RiskLevel::High | RiskLevel::Critical)
        && ir.system.operators.is_empty()
    {
        reasons.push("high/critical risk system must specify operators".into());
    }

    // 5. Must have at least one agent
    if ir.agents.is_empty() {
        reasons.push("at least one agent is required".into());
    }

    // 6. Every agent must have a non-empty name and role
    for agent in &ir.agents {
        if agent.name.trim().is_empty() {
            reasons.push("agent with empty name found".into());
        }
        if agent.role.trim().is_empty() {
            reasons.push(format!("agent '{}' has empty role", agent.name));
        }
    }

    if reasons.is_empty() {
        AdmissionDecision::Admit
    } else {
        AdmissionDecision::Reject(reasons)
    }
}
